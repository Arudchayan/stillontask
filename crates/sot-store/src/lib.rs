//! Tiny encrypted-at-rest state store for StillOnTask's aggregate usage and config state.
//!
//! # File format
//!
//! `state.bin` (and its previous generation, `state.bak`) is a single AEAD record:
//!
//! ```text
//! [ magic "SOTSTATE" (8) | version = 1 (1) | nonce (24) | XChaCha20-Poly1305 ciphertext + tag ]
//! ```
//!
//! The plaintext is UTF-8 JSON. The header (magic + version) is authenticated as
//! associated data. Every save draws a fresh 24-byte nonce and the 32-byte key is
//! drawn from the OS CSPRNG on first open. Nothing else is stored in the clear: the
//! header, nonce and ciphertext length are the only metadata in the file.
//!
//! `key.blob` holds the key wrapped by the caller's [`KeyWrap`] (for example DPAPI,
//! user scope). The caller owns the directory and its ACLs: pass a private directory
//! under `%LOCALAPPDATA%\StillOnTask\` (never Roaming). On Unix, files this crate
//! creates use mode `0600`.
//!
//! # Durability
//!
//! Saves write a uniquely named temp file in the same directory, `fsync` it, copy the
//! current valid primary to `state.bak` (also via temp + `fsync` + rename), then rename
//! the temp over `state.bin`. A crash at any point leaves either the old or the new
//! primary intact and the previous generation in `state.bak`. Loads fall back to
//! `state.bak` when the primary is missing, unreadable, or corrupt, and restore the
//! primary from it. A corrupt primary is never copied over a valid backup.
//!
//! # Threat model
//!
//! AEAD encryption protects data at rest against offline copies, other local users and
//! casual tampering, and makes tampering evident: a wrong key or any change to the
//! header, nonce, ciphertext or tag fails authentication. It does **not** stop same-user
//! malware, an administrator, or anything that can call the [`KeyWrap`] implementation:
//! while the store is open the key lives in this process's memory (zeroized on drop).
//! There is no plaintext fallback. A missing or unreadable key is an error, and the
//! caller must explicitly [`EncryptedStore::reset`] to start over. This is friction and
//! privacy hygiene, not a boundary against the logged-in user.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use zeroize::{Zeroize, Zeroizing};

const MAGIC: &[u8; 8] = b"SOTSTATE";
const VERSION: u8 = 1;
const HEADER_LEN: usize = MAGIC.len() + 1;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const MIN_RECORD_LEN: usize = HEADER_LEN + NONCE_LEN + TAG_LEN;
const KEY_LEN: usize = 32;

const KEY_FILE: &str = "key.blob";
const STATE_FILE: &str = "state.bin";
const BACKUP_FILE: &str = "state.bak";
const TMP_PREFIX: &str = ".sot-tmp-";

/// Wraps (protects) and unwraps the store's 256-bit data key.
///
/// `wrap` is called once when the store is created; `unwrap` is called on every later
/// [`EncryptedStore::open`]. The wrapped blob is stored verbatim in `key.blob`.
pub trait KeyWrap {
    fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, StoreError>;
    fn unwrap(&self, blob: &[u8]) -> Result<Vec<u8>, StoreError>;
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("store I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("store serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("store cryptographic operation failed")]
    Crypto,
    #[error("store data exists but the wrapped key is missing")]
    KeyMissing,
    #[error("key unwrap failed: {0}")]
    KeyUnwrap(String),
    #[error("unwrapped key is not a 256-bit key")]
    InvalidKey,
    #[error("store data is corrupt and no valid backup exists")]
    Corrupt,
    #[error("store file has an invalid header or is truncated")]
    Format,
}

/// An open encrypted state store. Holds the unwrapped key in memory (zeroized on drop).
pub struct EncryptedStore {
    dir: PathBuf,
    key: Zeroizing<[u8; KEY_LEN]>,
    save_lock: Mutex<()>,
}

impl fmt::Debug for EncryptedStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptedStore")
            .field("dir", &self.dir)
            .field("key", &"<redacted>")
            .finish()
    }
}

impl EncryptedStore {
    /// Open (or initialise) the store in `dir`.
    ///
    /// - Neither key nor data exists: generate a random 256-bit key, wrap it via
    ///   `key_wrap`, and write `key.blob` atomically.
    /// - Key exists: unwrap it. Data may be absent; [`load`](Self::load) then returns
    ///   `Ok(None)`.
    /// - Data exists but key is missing: [`StoreError::KeyMissing`]. There is no
    ///   plaintext fallback; the caller decides whether to offer
    ///   [`reset`](Self::reset).
    /// - Unwrap fails: [`StoreError::KeyUnwrap`]. Unwrapped key is not 32 bytes:
    ///   [`StoreError::InvalidKey`].
    pub fn open(dir: &Path, key_wrap: &dyn KeyWrap) -> Result<Self, StoreError> {
        cleanup_stale_temps(dir);

        let key_path = dir.join(KEY_FILE);
        let key_exists = exists(&key_path)?;
        let data_exists = exists(&dir.join(STATE_FILE))? || exists(&dir.join(BACKUP_FILE))?;

        if key_exists {
            let blob = fs::read(&key_path)?;
            let unwrapped = Zeroizing::new(
                key_wrap
                    .unwrap(&blob)
                    .map_err(|e| StoreError::KeyUnwrap(e.to_string()))?,
            );
            if unwrapped.len() != KEY_LEN {
                return Err(StoreError::InvalidKey);
            }
            let mut key = Zeroizing::new([0u8; KEY_LEN]);
            key.copy_from_slice(&unwrapped);
            return Ok(Self::new(dir.to_path_buf(), key));
        }

        if data_exists {
            return Err(StoreError::KeyMissing);
        }

        fs::create_dir_all(dir)?;
        let mut key = Zeroizing::new([0u8; KEY_LEN]);
        getrandom::fill(&mut key[..]).map_err(|_| StoreError::Crypto)?;
        let wrapped = key_wrap.wrap(&key[..])?;
        if wrapped.is_empty() {
            return Err(StoreError::KeyUnwrap(
                "key wrap produced an empty blob".to_owned(),
            ));
        }
        atomic_write(&key_path, &wrapped)?;
        Ok(Self::new(dir.to_path_buf(), key))
    }

    /// Decrypt and deserialize the payload. Returns `Ok(None)` if no data file exists
    /// yet (neither `state.bin` nor `state.bak`).
    ///
    /// If the primary is missing, fails authentication, or does not deserialize,
    /// the backup is tried; if the backup works, it is returned and best-effort
    /// restored as the primary. If neither yields a value, the result is
    /// [`StoreError::Corrupt`]. A real I/O error reading an existing file (for
    /// example a transient lock or a permission problem) is returned as
    /// [`StoreError::Io`] instead of being treated as corruption, so callers do
    /// not destroy recoverable data.
    pub fn load<T: DeserializeOwned>(&self) -> Result<Option<T>, StoreError> {
        let primary_path = self.dir.join(STATE_FILE);
        let backup_path = self.dir.join(BACKUP_FILE);

        let primary = match fs::read(&primary_path) {
            Ok(bytes) => Some(bytes),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(StoreError::Io(e)),
        };
        if let Some(bytes) = &primary
            && let Ok(value) = self.decode_value::<T>(bytes)
        {
            return Ok(Some(value));
        }

        let backup = match fs::read(&backup_path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound && primary.is_none() => {
                return Ok(None);
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(StoreError::Corrupt);
            }
            Err(e) => return Err(StoreError::Io(e)),
        };
        let value = self
            .decode_value::<T>(&backup)
            .map_err(|_| StoreError::Corrupt)?;
        // Best-effort: put the recovered generation back in place. If this fails the
        // backup is still intact and the next load retries.
        let _ = atomic_write(&primary_path, &backup);
        Ok(Some(value))
    }

    /// Serialize `value` to JSON, encrypt it with a fresh random nonce, and publish it
    /// atomically as `state.bin`, keeping the previous valid primary as `state.bak`.
    pub fn save<T: Serialize>(&self, value: &T) -> Result<(), StoreError> {
        let plaintext = Zeroizing::new(serde_json::to_vec(value)?);
        let record = self.encrypt_record(&plaintext)?;

        let _guard = self
            .save_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cleanup_stale_temps(&self.dir);

        let primary_path = self.dir.join(STATE_FILE);
        let backup_path = self.dir.join(BACKUP_FILE);

        // Write and fsync the new generation before touching either published file.
        let tmp_path = write_temp(&self.dir, &record)?;

        // Keep the current valid primary as the backup; on failure leave the store as
        // it was.
        if let Err(e) = self.backup_primary(&primary_path, &backup_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(e);
        }

        // Atomically publish the new primary. `rename` replaces an existing target on
        // both Unix and Windows.
        if let Err(e) = fs::rename(&tmp_path, &primary_path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(StoreError::Io(e));
        }
        sync_dir(&self.dir);
        Ok(())
    }

    /// Delete every store file in `dir`: state, backup, key, and leftover temp files.
    /// Idempotent: missing files and a missing directory are fine. Unrelated files in
    /// `dir` are left alone.
    pub fn reset(dir: &Path) -> Result<(), StoreError> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(StoreError::Io(e)),
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let is_store_file = matches!(name.as_ref(), KEY_FILE | STATE_FILE | BACKUP_FILE)
                || name.starts_with(TMP_PREFIX);
            if is_store_file {
                remove_if_exists(&entry.path())?;
            }
        }
        Ok(())
    }

    /// Directory this store was opened on.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn new(dir: PathBuf, key: Zeroizing<[u8; KEY_LEN]>) -> Self {
        Self {
            dir,
            key,
            save_lock: Mutex::new(()),
        }
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        let mut key = Key::from(*self.key);
        let cipher = XChaCha20Poly1305::new(&key);
        key.as_mut_slice().zeroize();
        cipher
    }

    fn encrypt_record(&self, plaintext: &[u8]) -> Result<Vec<u8>, StoreError> {
        let nonce_bytes = random_bytes::<NONCE_LEN>()?;
        let nonce = XNonce::from(nonce_bytes);
        let header = record_header();
        let ciphertext = self
            .cipher()
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext,
                    aad: &header,
                },
            )
            .map_err(|_| StoreError::Crypto)?;

        let mut record = Vec::with_capacity(MIN_RECORD_LEN + plaintext.len());
        record.extend_from_slice(&header);
        record.extend_from_slice(&nonce_bytes);
        record.extend_from_slice(&ciphertext);
        Ok(record)
    }

    fn decrypt_record(&self, record: &[u8]) -> Result<Vec<u8>, StoreError> {
        if record.len() < MIN_RECORD_LEN {
            return Err(StoreError::Format);
        }
        let (header, rest) = record.split_at(HEADER_LEN);
        if header != record_header().as_slice() {
            return Err(StoreError::Format);
        }
        let (nonce_bytes, ciphertext) = rest.split_at(NONCE_LEN);
        let nonce_bytes: [u8; NONCE_LEN] =
            nonce_bytes.try_into().map_err(|_| StoreError::Format)?;
        let nonce = XNonce::from(nonce_bytes);
        self.cipher()
            .decrypt(
                &nonce,
                Payload {
                    msg: ciphertext,
                    aad: header,
                },
            )
            .map_err(|_| StoreError::Crypto)
    }

    fn decode_value<T: DeserializeOwned>(&self, record: &[u8]) -> Result<T, StoreError> {
        let plaintext = Zeroizing::new(self.decrypt_record(record)?);
        Ok(serde_json::from_slice(&plaintext)?)
    }

    /// Copy the current primary to `state.bak` atomically, but only if it decrypts:
    /// a corrupt primary must never overwrite the last good backup.
    fn backup_primary(&self, primary_path: &Path, backup_path: &Path) -> Result<(), StoreError> {
        let current = match fs::read(primary_path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(StoreError::Io(e)),
        };
        if self.decrypt_record(&current).is_err() {
            return Ok(());
        }
        atomic_write(backup_path, &current)
    }
}

fn record_header() -> [u8; HEADER_LEN] {
    let mut header = [0u8; HEADER_LEN];
    header[..MAGIC.len()].copy_from_slice(MAGIC);
    header[MAGIC.len()] = VERSION;
    header
}

fn random_bytes<const N: usize>() -> Result<[u8; N], StoreError> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|_| StoreError::Crypto)?;
    Ok(bytes)
}

fn exists(path: &Path) -> Result<bool, StoreError> {
    match fs::metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(StoreError::Io(e)),
    }
}

fn remove_if_exists(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(StoreError::Io(e)),
    }
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Create a uniquely named temp file in `dir` (never reusing an existing name), write
/// `bytes`, and fsync it. Returns the temp path; the caller renames or removes it.
fn write_temp(dir: &Path, bytes: &[u8]) -> Result<PathBuf, StoreError> {
    for _ in 0..16 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let random = random_bytes::<8>()?;
        let name = format!(
            "{TMP_PREFIX}{}-{seq:x}-{:016x}",
            std::process::id(),
            u64::from_le_bytes(random)
        );
        let path = dir.join(name);

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(StoreError::Io(e)),
        };

        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        if let Err(e) = written {
            let _ = fs::remove_file(&path);
            return Err(StoreError::Io(e));
        }
        return Ok(path);
    }
    Err(StoreError::Io(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a unique temp file in the store directory",
    )))
}

/// Atomically replace `path` with `bytes`: temp file in the same directory, fsync,
/// rename over the target, then fsync the directory where supported.
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let dir = path.parent().ok_or_else(|| {
        StoreError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "store path has no parent directory",
        ))
    })?;
    let tmp = write_temp(dir, bytes)?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(StoreError::Io(e));
    }
    sync_dir(dir);
    Ok(())
}

/// Best-effort removal of leftover temp files from a crashed save or key write.
fn cleanup_stale_temps(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(TMP_PREFIX) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(unix)]
fn sync_dir(dir: &Path) {
    if let Ok(handle) = fs::File::open(dir) {
        let _ = handle.sync_all();
    }
}

#[cfg(not(unix))]
fn sync_dir(_dir: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_store() -> (tempfile::TempDir, EncryptedStore) {
        struct FixedKey;
        impl KeyWrap for FixedKey {
            fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, StoreError> {
                Ok(key.to_vec())
            }
            fn unwrap(&self, blob: &[u8]) -> Result<Vec<u8>, StoreError> {
                Ok(blob.to_vec())
            }
        }
        let dir = tempfile::tempdir().expect("tempdir");
        let store = EncryptedStore::open(dir.path(), &FixedKey).expect("open");
        (dir, store)
    }

    #[test]
    fn header_is_magic_then_version() {
        let header = record_header();
        assert_eq!(&header[..8], b"SOTSTATE");
        assert_eq!(header[8], 1);
        assert_eq!(HEADER_LEN, 9);
    }

    #[test]
    fn record_roundtrips() {
        let (_dir, store) = test_store();
        let record = store.encrypt_record(b"hello").expect("encrypt");
        assert_eq!(
            record.len(),
            HEADER_LEN + NONCE_LEN + b"hello".len() + TAG_LEN
        );
        assert_eq!(store.decrypt_record(&record).expect("decrypt"), b"hello");
    }

    #[test]
    fn format_errors_are_typed() {
        let (_dir, store) = test_store();
        let record = store.encrypt_record(b"hello").expect("encrypt");

        // Too short to even hold header + nonce + tag.
        for len in [0, 1, HEADER_LEN, HEADER_LEN + NONCE_LEN, MIN_RECORD_LEN - 1] {
            assert!(
                matches!(
                    store.decrypt_record(&record[..len]),
                    Err(StoreError::Format)
                ),
                "len {len} should be Format"
            );
        }

        // Long enough to parse, but missing bytes from the ciphertext/tag.
        assert!(matches!(
            store.decrypt_record(&record[..record.len() - 1]),
            Err(StoreError::Crypto)
        ));

        // Bad magic (every byte of it).
        for i in 0..MAGIC.len() {
            let mut bad = record.clone();
            bad[i] ^= 0x01;
            assert!(
                matches!(store.decrypt_record(&bad), Err(StoreError::Format)),
                "magic byte {i} should be Format"
            );
        }

        // Unsupported version.
        let mut bad = record.clone();
        bad[MAGIC.len()] = VERSION.wrapping_add(1);
        assert!(matches!(
            store.decrypt_record(&bad),
            Err(StoreError::Format)
        ));

        // Any change to the nonce, ciphertext, tag, or length is an auth failure.
        for i in HEADER_LEN..record.len() {
            let mut bad = record.clone();
            bad[i] ^= 0x80;
            assert!(
                matches!(store.decrypt_record(&bad), Err(StoreError::Crypto)),
                "byte {i} should fail authentication"
            );
        }
        let mut extended = record.clone();
        extended.push(0);
        assert!(matches!(
            store.decrypt_record(&extended),
            Err(StoreError::Crypto)
        ));
    }

    #[test]
    fn empty_plaintext_roundtrips() {
        let (_dir, store) = test_store();
        let record = store.encrypt_record(b"").expect("encrypt");
        assert_eq!(record.len(), MIN_RECORD_LEN);
        assert_eq!(store.decrypt_record(&record).expect("decrypt"), b"");
    }

    #[test]
    fn nonces_are_unique_and_ciphertexts_differ() {
        let (_dir, store) = test_store();
        let mut nonces = std::collections::HashSet::new();
        let mut records = std::collections::HashSet::new();
        for _ in 0..64 {
            let record = store.encrypt_record(b"same plaintext").expect("encrypt");
            let nonce = record[HEADER_LEN..HEADER_LEN + NONCE_LEN].to_vec();
            assert!(nonces.insert(nonce), "nonce reused");
            assert!(records.insert(record), "record repeated");
        }
    }
}
