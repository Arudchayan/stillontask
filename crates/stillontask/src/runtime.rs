//! Runtime state: validated config + `sot-core` engine + an encrypted
//! snapshot store (`sot-store` sealed with current-user DPAPI).
//!
//! Startup is lenient but explicit: recoverable store damage (missing key,
//! unwrap failure, corrupt/format/serde errors) resets the store directory and
//! starts fresh with a `history reset` log line; unexpected I/O errors keep the
//! engine in memory so the tray still works. Saves are throttled to one every
//! 30 seconds while dirty and forced on suspend and exit.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sot_core::{Engine, EngineSnapshot};
use sot_platform_windows::dpapi::{dpapi_protect, dpapi_unprotect};
use sot_store::{EncryptedStore, KeyWrap, StoreError};

use crate::paths::{AppPaths, ConfigLoadError, default_config, load_config};

/// Wrapper format version for [`StoredState`].
pub const STORED_STATE_VERSION: u32 = 1;
/// Schema version for the plaintext JSON export document.
pub const EXPORT_SCHEMA: u32 = 1;
/// File name of the plaintext export inside the app directory.
pub const EXPORT_FILE_NAME: &str = "export.json";
/// Minimum interval between periodic snapshot saves while dirty.
pub const SAVE_INTERVAL: Duration = Duration::from_secs(30);
/// Fixed DPAPI entropy binding the wrapped store key to this application.
const STORE_ENTROPY: &[u8] = b"StillOnTask.Store.v1";

/// On-disk payload inside the encrypted store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredState {
    /// Wrapper format version, currently [`STORED_STATE_VERSION`].
    pub version: u32,
    /// Complete engine state for the current logical day.
    pub engine: EngineSnapshot,
}

impl StoredState {
    /// Captures the engine snapshot into a storable payload.
    pub fn capture(engine: &Engine) -> Self {
        Self {
            version: STORED_STATE_VERSION,
            engine: engine.snapshot(),
        }
    }
}

/// Plaintext export document written by the tray's "Export data…" action.
///
/// The warning dialog tells the user this file is unencrypted. It carries only
/// the Tier-0 state already in the encrypted store: rule ids, usage seconds and
/// snapshot flags — never URLs, window titles or page content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportDocument {
    /// Export schema version, currently [`EXPORT_SCHEMA`].
    pub schema: u32,
    /// Unix timestamp in seconds when the export was produced.
    pub exported_at_unix: i64,
    /// Decrypted state payload, same shape as the encrypted store record.
    pub state: StoredState,
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs().min(i64::MAX as u64) as i64)
}

/// Serializes `state` as pretty-printed plaintext export JSON stamped with the
/// current Unix time.
pub fn export_json(state: &StoredState) -> Result<String, serde_json::Error> {
    export_json_at(state, unix_now())
}

/// Deterministic variant of [`export_json`] with an explicit timestamp.
pub fn export_json_at(
    state: &StoredState,
    exported_at_unix: i64,
) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&ExportDocument {
        schema: EXPORT_SCHEMA,
        exported_at_unix,
        state: state.clone(),
    })
}

/// Atomically writes `bytes` to `path`: create parent directories, write a
/// sibling temp file, fsync it, then rename over the target.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "export path has no parent directory".to_owned())?;
    fs::create_dir_all(parent).map_err(|err| format!("create {}: {err}", parent.display()))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(EXPORT_FILE_NAME);
    let tmp = parent.join(format!(".{name}.tmp-{}", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    result.map_err(|err| {
        let _ = fs::remove_file(&tmp);
        format!("write {}: {err}", path.display())
    })
}

/// Current-user DPAPI key wrapping for the encrypted store.
#[derive(Debug, Clone, Copy, Default)]
pub struct DpapiKeyWrap;

impl KeyWrap for DpapiKeyWrap {
    fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, StoreError> {
        dpapi_protect(key, Some(STORE_ENTROPY))
            .map_err(|err| StoreError::KeyUnwrap(format!("dpapi protect: {err}")))
    }

    fn unwrap(&self, blob: &[u8]) -> Result<Vec<u8>, StoreError> {
        dpapi_unprotect(blob, Some(STORE_ENTROPY))
            .map_err(|err| StoreError::KeyUnwrap(format!("dpapi unprotect: {err}")))
    }
}

/// Store failures a fresh store can recover from by resetting the directory.
/// `Serde` is included: a stored payload whose shape no longer deserializes is
/// just as unreadable as a corrupt record.
fn resets_history(err: &StoreError) -> bool {
    matches!(
        err,
        StoreError::KeyMissing
            | StoreError::KeyUnwrap(_)
            | StoreError::InvalidKey
            | StoreError::Corrupt
            | StoreError::Format
            | StoreError::Serde(_)
    )
}

/// Code-only error label for logs (no paths or payloads).
fn store_error_kind(err: &StoreError) -> &'static str {
    match err {
        StoreError::Io(_) => "io",
        StoreError::Serde(_) => "serde",
        StoreError::Crypto => "crypto",
        StoreError::KeyMissing => "key_missing",
        StoreError::KeyUnwrap(_) => "key_unwrap",
        StoreError::InvalidKey => "invalid_key",
        StoreError::Corrupt => "corrupt",
        StoreError::Format => "format",
    }
}

/// Result of opening and loading the encrypted store at startup.
pub struct StoreLoad {
    /// Open store; `None` when the tray must run in memory only.
    pub store: Option<EncryptedStore>,
    /// Previously saved state, when a valid one existed.
    pub state: Option<StoredState>,
    /// Code-only diagnostic lines for the log.
    pub log: Vec<String>,
}

fn reset_and_reopen(data_dir: &Path, log: &mut Vec<String>) -> Option<EncryptedStore> {
    if let Err(err) = EncryptedStore::reset(data_dir) {
        log.push(format!(
            "store reset failed ({}); running in memory",
            store_error_kind(&err)
        ));
        return None;
    }
    match EncryptedStore::open(data_dir, &DpapiKeyWrap) {
        Ok(store) => {
            log.push("history reset".to_owned());
            Some(store)
        }
        Err(err) => {
            log.push(format!(
                "store reopen failed ({}); running in memory",
                store_error_kind(&err)
            ));
            None
        }
    }
}

/// Opens the encrypted store in `data_dir` and loads [`StoredState`].
///
/// Logical damage (missing/unwrappable/invalid key, corrupt/format/serde
/// payload) resets the store and reopens an empty one. I/O errors never reset
/// or delete anything: they leave the caller without a store (in-memory mode)
/// so data survives transient sharing/permission failures.
pub fn open_and_load(data_dir: &Path) -> StoreLoad {
    let mut log = Vec::new();
    match EncryptedStore::open(data_dir, &DpapiKeyWrap) {
        Ok(store) => match store.load::<StoredState>() {
            Ok(state) => StoreLoad {
                store: Some(store),
                state,
                log,
            },
            Err(StoreError::Io(_)) => {
                log.push("store io error: running in memory".to_owned());
                StoreLoad {
                    store: None,
                    state: None,
                    log,
                }
            }
            Err(err) if resets_history(&err) => {
                log.push(format!(
                    "store load failed ({}); resetting history",
                    store_error_kind(&err)
                ));
                StoreLoad {
                    store: reset_and_reopen(data_dir, &mut log),
                    state: None,
                    log,
                }
            }
            Err(err) => {
                log.push(format!(
                    "store load failed ({}); running in memory",
                    store_error_kind(&err)
                ));
                StoreLoad {
                    store: None,
                    state: None,
                    log,
                }
            }
        },
        Err(StoreError::Io(_)) => {
            log.push("store io error: running in memory".to_owned());
            StoreLoad {
                store: None,
                state: None,
                log,
            }
        }
        Err(err) if resets_history(&err) => {
            log.push(format!(
                "store open failed ({}); resetting history",
                store_error_kind(&err)
            ));
            StoreLoad {
                store: reset_and_reopen(data_dir, &mut log),
                state: None,
                log,
            }
        }
        Err(err) => {
            log.push(format!(
                "store open failed ({}); running in memory",
                store_error_kind(&err)
            ));
            StoreLoad {
                store: None,
                state: None,
                log,
            }
        }
    }
}

/// Owns the engine, config paths and optional encrypted store for normal mode.
pub struct Runtime {
    engine: Engine,
    paths: AppPaths,
    store: Option<EncryptedStore>,
    config_error: Option<&'static str>,
    dirty: bool,
    last_save: Option<Instant>,
}

impl Runtime {
    /// Loads `config.toml`, opens the store and restores the engine.
    ///
    /// Never panics. Startup problems are returned as code-only log lines and
    /// `config_error` carries the short label when defaults were used.
    pub fn open(paths: AppPaths) -> (Self, Vec<String>) {
        let mut log = Vec::new();
        let (config, config_error) = match load_config(&paths.config) {
            Ok(config) => (config, None),
            Err(err) => {
                // Code-only summary: never log TOML snippets (they can embed
                // domains or group names from config.toml).
                log.push(err.log_summary());
                (default_config(), Some(err.label))
            }
        };
        let loaded = open_and_load(&paths.data_dir);
        log.extend(loaded.log);
        let mut dirty = false;
        let engine = match loaded.state {
            Some(state) if state.version == STORED_STATE_VERSION => {
                Engine::restore(config, state.engine)
            }
            Some(_) => {
                log.push("stored state version unsupported; starting fresh".to_owned());
                dirty = true;
                Engine::new(config)
            }
            None => Engine::new(config),
        };
        let runtime = Self {
            engine,
            paths,
            store: loaded.store,
            config_error,
            dirty,
            last_save: None,
        };
        (runtime, log)
    }

    /// The live engine.
    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// The live engine for ticks, actions and stop-for-today.
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    /// Short label of the startup config problem, when defaults are in use.
    pub fn config_error(&self) -> Option<&'static str> {
        self.config_error
    }

    /// Path of the `config.toml` this runtime loaded (and reloads from).
    pub fn config_path(&self) -> &Path {
        &self.paths.config
    }

    /// Marks the snapshot as changed so the next eligible save writes it.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Re-reads `config.toml` and restores the current snapshot onto it.
    ///
    /// On any read or parse error the old engine stays live and the error is
    /// returned for logging; nothing is changed.
    pub fn reload_config(&mut self) -> Result<(), ConfigLoadError> {
        let config = load_config(&self.paths.config)?;
        self.engine = Engine::restore(config, self.engine.snapshot());
        self.config_error = None;
        self.dirty = true;
        Ok(())
    }

    /// Path of the plaintext JSON export (`<root>/export.json`).
    pub fn export_path(&self) -> PathBuf {
        self.paths.root.join(EXPORT_FILE_NAME)
    }

    /// Writes the current snapshot as pretty plaintext JSON to
    /// [`Self::export_path`] and returns the path written.
    ///
    /// Works in memory-only mode too: the export reflects the live engine, not
    /// just the last throttled save.
    pub fn export_data(&self) -> Result<PathBuf, String> {
        let state = StoredState::capture(&self.engine);
        let json = export_json(&state).map_err(|err| format!("serialize: {err}"))?;
        let path = self.export_path();
        write_atomic(&path, json.as_bytes())?;
        Ok(path)
    }

    /// Deletes all usage history and encryption keys, then replaces the engine
    /// with a fresh one built from the current config and persists it.
    ///
    /// `config.toml` is never touched: only the store directory's key/state
    /// files are removed via [`EncryptedStore::reset`]. If any step fails the
    /// error is returned (never swallowed) and the caller must report it.
    pub fn reset_data(&mut self) -> Result<(), String> {
        EncryptedStore::reset(&self.paths.data_dir)
            .map_err(|err| format!("reset store: {}", store_error_kind(&err)))?;

        // The old store handle held a key that no longer exists on disk.
        self.store = None;
        let config = self.engine.config().clone();
        self.engine = Engine::new(config);
        self.dirty = true;
        self.last_save = None;

        let store = EncryptedStore::open(&self.paths.data_dir, &DpapiKeyWrap)
            .map_err(|err| format!("reopen store: {}", store_error_kind(&err)))?;
        let state = StoredState::capture(&self.engine);
        let saved = store.save(&state);
        // Keep the reopened store even if the first save failed so the next
        // periodic save can retry with the fresh state.
        self.store = Some(store);
        match saved {
            Ok(()) => {
                self.dirty = false;
                self.last_save = Some(Instant::now());
                Ok(())
            }
            Err(err) => Err(format!("save fresh state: {}", store_error_kind(&err))),
        }
    }

    /// Saves the snapshot when dirty and due (or immediately with `force`).
    ///
    /// Returns a code-only log line when a save was attempted and failed, so
    /// the caller can log it; success and skips are silent.
    pub fn maybe_save(&mut self, now: Instant, force: bool) -> Option<String> {
        if !self.dirty {
            return None;
        }
        if !force
            && self
                .last_save
                .is_some_and(|last| now.saturating_duration_since(last) < SAVE_INTERVAL)
        {
            return None;
        }
        let Some(store) = self.store.as_ref() else {
            // In-memory mode has nothing to persist; stop retrying.
            self.dirty = false;
            return None;
        };
        let state = StoredState::capture(&self.engine);
        match store.save(&state) {
            Ok(()) => {
                self.dirty = false;
                self.last_save = Some(now);
                None
            }
            Err(err) => {
                // Throttle retries to one per interval as well.
                self.last_save = Some(now);
                Some(format!("store save failed ({})", store_error_kind(&err)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::{DEFAULT_CONFIG_TOML, ensure_default_config};
    use sot_core::{Now, Observation};
    use std::fs;

    fn fresh_paths(dir: &tempfile::TempDir) -> AppPaths {
        let paths = AppPaths::from_local_app_data(dir.path());
        ensure_default_config(&paths).expect("default config");
        paths
    }

    #[test]
    fn dpapi_key_wrap_roundtrips_and_rejects_tampering() {
        let key: Vec<u8> = (0..32u8).collect();
        let wrap = DpapiKeyWrap;
        let blob = wrap.wrap(&key).expect("wrap");
        assert_ne!(blob, key, "DPAPI output must not be the plaintext key");
        assert_eq!(wrap.unwrap(&blob).expect("unwrap"), key);

        // Fresh wrap produces different ciphertext for the same key.
        let again = wrap.wrap(&key).expect("wrap again");
        assert_ne!(blob, again);
        assert_eq!(wrap.unwrap(&again).expect("unwrap again"), key);

        let mut tampered = blob.clone();
        tampered[blob.len() / 2] ^= 0x5a;
        assert!(matches!(
            wrap.unwrap(&tampered),
            Err(StoreError::KeyUnwrap(_))
        ));
        assert!(wrap.unwrap(&[]).is_err());
    }

    #[test]
    fn store_roundtrip_reopen_and_missing_key_reset() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);

        // First open: fresh store and fresh engine.
        let (mut rt, log) = Runtime::open(paths.clone());
        assert!(rt.store.is_some(), "store opened: {log:?}");
        assert!(rt.config_error().is_none());
        assert!(!log.iter().any(|line| line.contains("reset")), "{log:?}");
        assert_eq!(rt.engine().snapshot().day, None);

        // Mutate, save, drop.
        rt.engine_mut().stop_for_today();
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        assert!(rt.engine().snapshot().stop_for_today);
        assert!(paths.data_dir.join("key.blob").exists());
        assert!(paths.data_dir.join("state.bin").exists());
        drop(rt);

        // Reopen: the snapshot comes back.
        let (rt2, log2) = Runtime::open(paths.clone());
        assert!(!log2.iter().any(|line| line.contains("reset")), "{log2:?}");
        assert!(rt2.engine().snapshot().stop_for_today);
        let restored_usage = rt2.engine().rule_status();
        assert_eq!(restored_usage.len(), 2);
        drop(rt2);

        // Missing-key reset path: keep the data, remove the wrapped key.
        fs::remove_file(paths.data_dir.join("key.blob")).expect("remove key");
        let (mut rt3, log3) = Runtime::open(paths.clone());
        assert!(
            log3.iter().any(|line| line == "history reset"),
            "expected history reset: {log3:?}"
        );
        assert!(rt3.store.is_some());
        let fresh = Engine::new(rt3.engine().config().clone()).snapshot();
        assert_eq!(rt3.engine().snapshot(), fresh, "engine must be fresh");
        assert!(!rt3.engine().snapshot().stop_for_today);
        // A new key was created and saving works again.
        assert!(paths.data_dir.join("key.blob").exists());
        rt3.engine_mut().stop_for_today();
        rt3.mark_dirty();
        assert_eq!(rt3.maybe_save(Instant::now(), true), None);
        drop(rt3);

        let (rt4, log4) = Runtime::open(paths.clone());
        assert!(!log4.iter().any(|line| line.contains("reset")), "{log4:?}");
        assert!(rt4.engine().snapshot().stop_for_today);
    }

    #[test]
    fn corrupt_state_is_reset_but_unwritable_store_falls_back_to_memory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);

        let (mut rt, _) = Runtime::open(paths.clone());
        rt.engine_mut().stop_for_today();
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        drop(rt);

        // Corrupt primary and backup: reset recovers.
        fs::write(paths.data_dir.join("state.bin"), b"garbage").expect("corrupt primary");
        fs::write(paths.data_dir.join("state.bak"), b"garbage").expect("corrupt backup");
        let (rt, log) = Runtime::open(paths.clone());
        assert!(log.iter().any(|line| line == "history reset"), "{log:?}");
        assert!(rt.store.is_some());
        assert!(!rt.engine().snapshot().stop_for_today);
        drop(rt);

        // A data directory that cannot be created behaves like an I/O error:
        // run in memory and still load the config.
        let blocker = dir.path().join("not-a-dir");
        fs::write(&blocker, b"file").expect("blocker file");
        let bad = AppPaths::under(blocker.join("StillOnTask"));
        let (mut rt, log) = Runtime::open(bad);
        assert!(
            log.iter().any(|line| line.contains("running in memory")),
            "{log:?}"
        );
        assert!(rt.store.is_none());
        // In-memory mode never errors on save and clears dirty.
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        assert!(!rt.dirty);
    }

    #[test]
    fn saves_are_throttled_to_thirty_seconds_and_force_flushes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        let (mut rt, _) = Runtime::open(paths);
        assert!(rt.store.is_some());
        let t0 = Instant::now();

        // Not dirty: no save.
        assert_eq!(rt.maybe_save(t0, false), None);
        assert!(rt.last_save.is_none());

        // First dirty save happens immediately, then waits 30 s.
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(t0, false), None);
        assert!(!rt.dirty);
        assert_eq!(rt.last_save, Some(t0));

        rt.mark_dirty();
        assert_eq!(rt.maybe_save(t0 + Duration::from_secs(29), false), None);
        assert!(rt.dirty, "within 30 s the snapshot must not be rewritten");
        assert_eq!(rt.maybe_save(t0 + Duration::from_secs(30), false), None);
        assert!(!rt.dirty);

        // Force ignores the interval.
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(t0 + Duration::from_secs(31), true), None);
        assert!(!rt.dirty);
        assert_eq!(rt.last_save, Some(t0 + Duration::from_secs(31)));
    }

    #[test]
    fn reload_config_keeps_the_old_engine_on_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        let (mut rt, _) = Runtime::open(paths.clone());
        rt.engine_mut().stop_for_today();
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);

        let new_config = r#"
schema = 1
[[rules]]
id = "only_rule"
target = { kind = "app", exe = "notepad.exe" }
daily_limit_sec = 600
"#;
        fs::write(&paths.config, new_config).expect("write config");
        rt.reload_config().expect("reload");
        assert_eq!(rt.engine().config().rules.len(), 1);
        assert_eq!(rt.engine().config().rules[0].id, "only_rule");
        // Snapshot state survives the swap (stop_for_today is day-independent).
        assert!(rt.engine().snapshot().stop_for_today);
        assert!(rt.dirty);

        fs::write(&paths.config, "schema = 99\n").expect("write bad config");
        let err = rt.reload_config().expect_err("invalid schema");
        assert_eq!(err.label, "config invalid");
        assert_eq!(rt.engine().config().rules[0].id, "only_rule");
        assert!(rt.engine().snapshot().stop_for_today);
    }

    #[test]
    fn startup_with_bad_or_missing_config_falls_back_to_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        // Config is missing entirely.
        let (rt, log) = Runtime::open(paths.clone());
        assert_eq!(rt.config_error(), Some("config missing"));
        assert_eq!(rt.engine().config().rules.len(), 2);
        assert!(
            log.iter().any(|line| line.contains("config missing")),
            "{log:?}"
        );
        drop(rt);

        fs::create_dir_all(&paths.root).expect("mkdir");
        fs::write(&paths.config, "schema = 1\nrules = 'nope'\n").expect("write");
        let (rt, log) = Runtime::open(paths.clone());
        assert_eq!(rt.config_error(), Some("config invalid"));
        assert_eq!(rt.engine().config().rules[0].id, "social-30");
        assert!(
            log.iter().any(|line| line.contains("config invalid")),
            "{log:?}"
        );
        drop(rt);

        // Parse errors log only label + position, never the TOML snippet
        // (which can embed domains or group names).
        fs::write(
            &paths.config,
            "schema = 1\n[groups.social]\ndomains = \"x.com\"\n",
        )
        .expect("write");
        let (rt, log) = Runtime::open(paths.clone());
        assert_eq!(rt.config_error(), Some("config invalid"));
        assert!(
            log.iter()
                .any(|line| line.starts_with("config invalid (line 3, col ")),
            "{log:?}"
        );
        assert!(
            log.iter()
                .all(|line| !line.contains("x.com") && !line.contains("social")),
            "{log:?}"
        );
        drop(rt);

        // A valid config clears the error.
        fs::write(&paths.config, DEFAULT_CONFIG_TOML).expect("write");
        let (rt, _) = Runtime::open(paths);
        assert!(rt.config_error().is_none());
    }

    #[test]
    fn store_io_errors_keep_files_and_run_in_memory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        let (mut rt, _) = Runtime::open(paths.clone());
        rt.engine_mut().stop_for_today();
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        drop(rt);
        let key_before = fs::read(paths.data_dir.join("key.blob")).expect("key blob");

        // A directory where state.bin belongs forces a real read I/O error.
        let state_path = paths.data_dir.join("state.bin");
        fs::remove_file(&state_path).expect("remove state");
        fs::create_dir(&state_path).expect("state dir");
        fs::write(state_path.join("keep"), b"marker").expect("marker");

        let (mut rt, log) = Runtime::open(paths.clone());
        assert!(
            log.iter()
                .any(|line| line == "store io error: running in memory"),
            "{log:?}"
        );
        assert!(!log.iter().any(|line| line.contains("reset")), "{log:?}");
        assert!(rt.store.is_none());
        // Nothing was reset or deleted.
        assert_eq!(
            fs::read(paths.data_dir.join("key.blob")).expect("key kept"),
            key_before
        );
        assert!(state_path.is_dir());
        assert_eq!(
            fs::read(state_path.join("keep")).expect("marker kept"),
            b"marker"
        );

        // The engine still runs and counts usage in memory.
        let start = Now::at(2026, 1, 12, 10, 0, 0);
        let obs = Observation::new("chrome.exe", Some("x.com"), false);
        for offset in 0..5 {
            rt.engine_mut()
                .tick(Now::from_unix(start.unix() + offset, 0), Some(&obs), true);
        }
        assert!(rt.engine().rule_status().iter().any(|s| s.usage_sec == 5));
        // In-memory saves are no-ops and never touch the blocked path.
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        assert!(state_path.is_dir());
    }

    #[test]
    fn store_open_io_error_keeps_files_and_runs_in_memory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        fs::create_dir_all(paths.data_dir.join("key.blob")).expect("key dir");
        fs::write(paths.data_dir.join("state.bin"), b"keep").expect("state file");

        let (rt, log) = Runtime::open(paths.clone());
        assert!(
            log.iter()
                .any(|line| line == "store io error: running in memory"),
            "{log:?}"
        );
        assert!(!log.iter().any(|line| line.contains("reset")), "{log:?}");
        assert!(rt.store.is_none());
        assert!(paths.data_dir.join("key.blob").is_dir());
        assert_eq!(
            fs::read(paths.data_dir.join("state.bin")).expect("state kept"),
            b"keep"
        );
    }

    fn tick_social(rt: &mut Runtime, seconds: u64) {
        let start = Now::at(2026, 1, 12, 10, 0, 0);
        let obs = Observation::new("chrome.exe", Some("x.com"), false);
        for offset in 0..seconds {
            rt.engine_mut().tick(
                Now::from_unix(start.unix() + offset as i64, 0),
                Some(&obs),
                true,
            );
        }
    }

    #[test]
    fn export_json_has_schema_timestamp_and_state_and_roundtrips() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        let (mut rt, _) = Runtime::open(paths.clone());
        tick_social(&mut rt, 30);
        let expected = StoredState::capture(rt.engine());
        let social = expected
            .engine
            .rules
            .iter()
            .find(|rule| rule.rule_id == "social-30")
            .expect("social rule snapshot");
        assert_eq!(social.usage_sec, 30);
        assert!(expected.engine.day.is_some());

        // Deterministic helper: top-level keys, schema, timestamp and state.
        let fixed = export_json_at(&expected, 1_767_225_600).expect("export json");
        assert!(fixed.contains('\n'), "export must be pretty-printed");
        let value: serde_json::Value = serde_json::from_str(&fixed).expect("valid JSON");
        let object = value.as_object().expect("top-level object");
        assert_eq!(object.len(), 3);
        assert_eq!(value["schema"], EXPORT_SCHEMA);
        assert_eq!(value["exported_at_unix"], 1_767_225_600i64);
        assert_eq!(value["state"]["version"], STORED_STATE_VERSION);
        assert_eq!(value["state"]["engine"]["stop_for_today"], false);
        assert_eq!(value["state"]["engine"]["rules"][0]["rule_id"], "social-30");
        assert_eq!(value["state"]["engine"]["rules"][0]["usage_sec"], 30);
        let document: ExportDocument = serde_json::from_str(&fixed).expect("round-trip");
        assert_eq!(document.schema, EXPORT_SCHEMA);
        assert_eq!(document.exported_at_unix, 1_767_225_600);
        assert_eq!(document.state, expected);

        // Public helper stamps the current time.
        let stamped: ExportDocument =
            serde_json::from_str(&export_json(&expected).expect("stamped json"))
                .expect("parse stamped");
        assert_eq!(stamped.schema, EXPORT_SCHEMA);
        assert!(stamped.exported_at_unix > 1_600_000_000);
        assert_eq!(stamped.state, expected);

        // Runtime::export_data writes to <root>/export.json, replacing any old file.
        let export_path = paths.root.join("export.json");
        assert_eq!(rt.export_path(), export_path);
        fs::write(&export_path, "stale export").expect("stale export");
        let written = rt.export_data().expect("export data");
        assert_eq!(written, export_path);
        let on_disk: ExportDocument =
            serde_json::from_str(&fs::read_to_string(&export_path).expect("read export"))
                .expect("parse export");
        assert_eq!(on_disk.schema, EXPORT_SCHEMA);
        assert_eq!(on_disk.state, expected);
        assert!(
            !fs::read_to_string(&export_path)
                .expect("read")
                .contains("stale")
        );
        // Atomic write leaves no temp file and never touches config.
        let leftovers: Vec<String> = fs::read_dir(&paths.root)
            .expect("read root")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        assert!(paths.config.exists());
    }

    #[test]
    fn reset_data_clears_store_and_engine_but_keeps_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = fresh_paths(&dir);
        let config_before = fs::read_to_string(&paths.config).expect("config");
        let (mut rt, _) = Runtime::open(paths.clone());
        tick_social(&mut rt, 90);
        rt.engine_mut().stop_for_today();
        rt.mark_dirty();
        assert_eq!(rt.maybe_save(Instant::now(), true), None);
        assert!(paths.data_dir.join("key.blob").exists());
        assert!(paths.data_dir.join("state.bin").exists());
        let old_key = fs::read(paths.data_dir.join("key.blob")).expect("old key");
        let old_state = fs::read(paths.data_dir.join("state.bin")).expect("old state");
        assert!(rt.engine().snapshot().day.is_some());
        assert!(rt.engine().rule_status().iter().any(|s| s.usage_sec > 0));
        assert!(rt.engine().snapshot().stop_for_today);

        rt.reset_data().expect("reset data");

        // Fresh engine: no day, no usage, not stopped, config intact.
        let fresh = Engine::new(rt.engine().config().clone()).snapshot();
        assert_eq!(rt.engine().snapshot(), fresh);
        assert_eq!(rt.engine().snapshot().day, None);
        assert!(!rt.engine().snapshot().stop_for_today);
        assert!(rt.engine().rule_status().iter().all(|s| s.usage_sec == 0));
        assert_eq!(
            fs::read_to_string(&paths.config).expect("config kept"),
            config_before
        );
        // New key and fresh snapshot were persisted; old ciphertext is gone.
        assert!(rt.store.is_some());
        let new_key = fs::read(paths.data_dir.join("key.blob")).expect("new key");
        assert_ne!(new_key, old_key);
        let new_state = fs::read(paths.data_dir.join("state.bin")).expect("new state");
        assert_ne!(new_state, old_state);
        drop(rt);

        // Reopening loads the fresh snapshot without a history reset.
        let (rt2, log) = Runtime::open(paths.clone());
        assert!(!log.iter().any(|line| line.contains("reset")), "{log:?}");
        let expected = Engine::new(rt2.engine().config().clone()).snapshot();
        assert_eq!(rt2.engine().snapshot(), expected);
        assert_eq!(
            fs::read_to_string(&paths.config).expect("config kept"),
            config_before
        );
    }

    #[test]
    fn failed_reset_reports_error_and_leaves_engine_untouched() {
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::from_local_app_data(dir.path());
        fs::create_dir_all(&paths.root).expect("mkdir");
        // A file where the store directory belongs makes EncryptedStore::reset fail.
        fs::write(&paths.data_dir, b"not a directory").expect("blocker");
        let (mut rt, _) = Runtime::open(paths);
        assert!(rt.store.is_none());
        rt.engine_mut().stop_for_today();
        let before = rt.engine().snapshot();

        let err = rt.reset_data().expect_err("reset must report failure");
        assert!(err.starts_with("reset store:"), "{err}");
        assert_eq!(rt.engine().snapshot(), before);
        assert!(rt.store.is_none());
    }
}
