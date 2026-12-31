//! Runtime state: validated config + `sot-core` engine + an encrypted
//! snapshot store (`sot-store` sealed with current-user DPAPI).
//!
//! Startup is lenient but explicit: recoverable store damage (missing key,
//! unwrap failure, corrupt/format/serde errors) resets the store directory and
//! starts fresh with a `history reset` log line; unexpected I/O errors keep the
//! engine in memory so the tray still works. Saves are throttled to one every
//! 30 seconds while dirty and forced on suspend and exit.

use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sot_core::{Engine, EngineSnapshot};
use sot_platform_windows::dpapi::{dpapi_protect, dpapi_unprotect};
use sot_store::{EncryptedStore, KeyWrap, StoreError};

use crate::paths::{AppPaths, ConfigLoadError, default_config, load_config};

/// Wrapper format version for [`StoredState`].
pub const STORED_STATE_VERSION: u32 = 1;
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
/// Recoverable damage resets the store and reopens an empty one; unexpected
/// errors leave the caller without a store (in-memory mode).
pub fn open_and_load(data_dir: &Path) -> StoreLoad {
    let mut log = Vec::new();
    match EncryptedStore::open(data_dir, &DpapiKeyWrap) {
        Ok(store) => match store.load::<StoredState>() {
            Ok(state) => StoreLoad {
                store: Some(store),
                state,
                log,
            },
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
                log.push(format!("{}: {}", err.label, err.detail));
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

        // A valid config clears the error.
        fs::write(&paths.config, DEFAULT_CONFIG_TOML).expect("write");
        let (rt, _) = Runtime::open(paths);
        assert!(rt.config_error().is_none());
    }
}
