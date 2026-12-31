use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use sot_store::{EncryptedStore, KeyWrap, StoreError};
use tempfile::TempDir;

const KEY_FILE: &str = "key.blob";
const STATE_FILE: &str = "state.bin";
const BACKUP_FILE: &str = "state.bak";
const MAGIC: &[u8; 9] = b"SOTSTATE\x01";
const HEADER_LEN: usize = 9;
const NONCE_LEN: usize = 24;
const TAG_LEN: usize = 16;
const MIN_RECORD_LEN: usize = HEADER_LEN + NONCE_LEN + TAG_LEN;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct State {
    schema: u32,
    totals: Vec<Usage>,
    note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Usage {
    key: String,
    seconds: u64,
}

fn sample(note: &str) -> State {
    State {
        schema: 1,
        totals: vec![
            Usage {
                key: "example.com".to_owned(),
                seconds: 1_200,
            },
            Usage {
                key: "news.example.org".to_owned(),
                seconds: 345,
            },
        ],
        note: note.to_owned(),
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("read_dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

/// Toy `KeyWrap` for tests: XOR with a per-instance mask, with call counters and
/// injectable failures. Not real protection; the production impl is DPAPI.
struct TestWrap {
    mask: u8,
    wrap_calls: AtomicUsize,
    unwrap_calls: AtomicUsize,
    fail_wrap: bool,
    fail_unwrap: bool,
    wrap_result: Option<Vec<u8>>,
    unwrap_result: Option<Vec<u8>>,
    last_wrapped_key: Mutex<Option<Vec<u8>>>,
}

impl TestWrap {
    fn new(mask: u8) -> Self {
        Self {
            mask,
            wrap_calls: AtomicUsize::new(0),
            unwrap_calls: AtomicUsize::new(0),
            fail_wrap: false,
            fail_unwrap: false,
            wrap_result: None,
            unwrap_result: None,
            last_wrapped_key: Mutex::new(None),
        }
    }

    fn failing_wrap() -> Self {
        Self {
            fail_wrap: true,
            ..Self::new(0)
        }
    }

    fn failing_unwrap() -> Self {
        Self {
            fail_unwrap: true,
            ..Self::new(0)
        }
    }

    fn with_wrap_result(mut self, blob: Vec<u8>) -> Self {
        self.wrap_result = Some(blob);
        self
    }

    fn with_unwrap_result(mut self, key: Vec<u8>) -> Self {
        self.unwrap_result = Some(key);
        self
    }

    fn wrap_calls(&self) -> usize {
        self.wrap_calls.load(Ordering::SeqCst)
    }

    fn unwrap_calls(&self) -> usize {
        self.unwrap_calls.load(Ordering::SeqCst)
    }

    fn wrapped_key(&self) -> Vec<u8> {
        self.last_wrapped_key
            .lock()
            .expect("lock")
            .clone()
            .expect("wrap was never called")
    }
}

impl KeyWrap for TestWrap {
    fn wrap(&self, key: &[u8]) -> Result<Vec<u8>, StoreError> {
        self.wrap_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_wrap {
            return Err(StoreError::KeyUnwrap("wrap boom".to_owned()));
        }
        *self.last_wrapped_key.lock().expect("lock") = Some(key.to_vec());
        if let Some(blob) = &self.wrap_result {
            return Ok(blob.clone());
        }
        let mut blob = vec![0x5A, 0xC3];
        blob.extend(key.iter().map(|b| b ^ self.mask));
        Ok(blob)
    }

    fn unwrap(&self, blob: &[u8]) -> Result<Vec<u8>, StoreError> {
        self.unwrap_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_unwrap {
            return Err(StoreError::Io(std::io::Error::other("dpapi unavailable")));
        }
        if let Some(key) = &self.unwrap_result {
            return Ok(key.clone());
        }
        if blob.len() < 2 || blob[0] != 0x5A || blob[1] != 0xC3 {
            return Err(StoreError::KeyUnwrap("bad blob marker".to_owned()));
        }
        Ok(blob[2..].iter().map(|b| b ^ self.mask).collect())
    }
}

#[test]
fn fresh_store_creates_key_and_loads_none() {
    let dir = TempDir::new().expect("tempdir");
    let wrap = TestWrap::new(0x11);

    let store = EncryptedStore::open(dir.path(), &wrap).expect("open");

    assert_eq!(store.dir(), dir.path());
    assert_eq!(wrap.wrap_calls(), 1);
    assert_eq!(wrap.unwrap_calls(), 0);
    assert_eq!(store.load::<State>().expect("load"), None);
    assert_eq!(names(dir.path()), vec![KEY_FILE]);

    let key = wrap.wrapped_key();
    assert_eq!(key.len(), 32);
    let blob = fs::read(dir.path().join(KEY_FILE)).expect("key.blob");
    assert_ne!(blob, key);
    assert!(!contains(&blob, &key));
}

#[test]
fn open_creates_missing_nested_directory() {
    let root = TempDir::new().expect("tempdir");
    let dir = root.path().join("nested").join("stillontask").join("data");
    let wrap = TestWrap::new(0xB1);

    let store = EncryptedStore::open(&dir, &wrap).expect("open");
    assert!(dir.is_dir());
    store.save(&sample("nested")).expect("save");
    assert_eq!(store.load::<State>().expect("load"), Some(sample("nested")));
}

#[test]
fn roundtrip_overwrite_and_backup() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x22)).expect("open");

    let v1 = sample("first");
    store.save(&v1).expect("save v1");
    assert_eq!(store.load::<State>().expect("load v1"), Some(v1.clone()));
    let first_bytes = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    assert!(!dir.path().join(BACKUP_FILE).exists());
    assert!(first_bytes.starts_with(MAGIC));

    let v2 = sample("second");
    store.save(&v2).expect("save v2");
    assert_eq!(store.load::<State>().expect("load v2"), Some(v2.clone()));
    let second_bytes = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    assert_ne!(first_bytes, second_bytes);
    assert_eq!(
        fs::read(dir.path().join(BACKUP_FILE)).expect("state.bak"),
        first_bytes
    );
    assert_eq!(names(dir.path()), vec![KEY_FILE, BACKUP_FILE, STATE_FILE]);

    let v3 = sample("third");
    store.save(&v3).expect("save v3");
    assert_eq!(store.load::<State>().expect("load v3"), Some(v3));
    assert_eq!(
        fs::read(dir.path().join(BACKUP_FILE)).expect("state.bak"),
        second_bytes
    );
}

#[test]
fn persists_across_reopen_with_same_key_wrap() {
    let dir = TempDir::new().expect("tempdir");
    let value = sample("persisted");

    {
        let wrap = TestWrap::new(0x33);
        let store = EncryptedStore::open(dir.path(), &wrap).expect("open");
        store.save(&value).expect("save");
        assert_eq!(wrap.wrap_calls(), 1);
        assert_eq!(wrap.unwrap_calls(), 0);
    }

    let wrap = TestWrap::new(0x33);
    let store = EncryptedStore::open(dir.path(), &wrap).expect("reopen");
    assert_eq!(wrap.wrap_calls(), 0);
    assert_eq!(wrap.unwrap_calls(), 1);
    assert_eq!(store.load::<State>().expect("load"), Some(value));

    // A third open unwraps again and still reads the same state.
    let wrap = TestWrap::new(0x33);
    let store = EncryptedStore::open(dir.path(), &wrap).expect("reopen again");
    assert_eq!(wrap.wrap_calls(), 0);
    assert_eq!(wrap.unwrap_calls(), 1);
    assert_eq!(
        store.load::<State>().expect("load"),
        Some(sample("persisted"))
    );
}

#[test]
fn key_present_but_data_missing_loads_none_without_rewrapping() {
    let dir = TempDir::new().expect("tempdir");
    {
        let wrap = TestWrap::new(0x44);
        drop(EncryptedStore::open(dir.path(), &wrap).expect("open"));
        assert_eq!(wrap.wrap_calls(), 1);
    }

    let wrap = TestWrap::new(0x44);
    let store = EncryptedStore::open(dir.path(), &wrap).expect("reopen");
    assert_eq!(wrap.wrap_calls(), 0);
    assert_eq!(wrap.unwrap_calls(), 1);
    assert_eq!(store.load::<State>().expect("load"), None);
    assert_eq!(names(dir.path()), vec![KEY_FILE]);
}

#[test]
fn wrong_key_fails_authentication() {
    let dir = TempDir::new().expect("tempdir");
    {
        let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x01)).expect("open");
        store.save(&sample("secret")).expect("save");
    }

    // A different mask unwraps to a different 32-byte key, so open succeeds but the
    // AEAD tag does not verify.
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x02)).expect("open");
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));
    assert!(!dir.path().join(BACKUP_FILE).exists());

    // The right key still works afterwards.
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x01)).expect("open");
    assert_eq!(store.load::<State>().expect("load"), Some(sample("secret")));
}

#[test]
fn missing_key_with_existing_data_is_key_missing() {
    let dir = TempDir::new().expect("tempdir");
    {
        let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x55)).expect("open");
        store.save(&sample("no plaintext fallback")).expect("save");
    }
    fs::remove_file(dir.path().join(KEY_FILE)).expect("remove key");

    let wrap = TestWrap::new(0x55);
    let err = EncryptedStore::open(dir.path(), &wrap).expect_err("must fail");
    assert!(matches!(err, StoreError::KeyMissing), "got {err:?}");
    // No fallback key was created, no unwrap attempted, data untouched.
    assert_eq!(wrap.wrap_calls(), 0);
    assert_eq!(wrap.unwrap_calls(), 0);
    assert!(!dir.path().join(KEY_FILE).exists());
    let raw = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    assert!(raw.starts_with(MAGIC));
    assert!(!contains(&raw, b"no plaintext fallback"));

    // Same when only the backup generation remains.
    let dir = TempDir::new().expect("tempdir");
    {
        let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x56)).expect("open");
        store.save(&sample("one")).expect("save");
        store.save(&sample("two")).expect("save");
    }
    fs::remove_file(dir.path().join(STATE_FILE)).expect("remove primary");
    fs::remove_file(dir.path().join(KEY_FILE)).expect("remove key");
    assert!(dir.path().join(BACKUP_FILE).exists());
    assert!(matches!(
        EncryptedStore::open(dir.path(), &TestWrap::new(0x56)),
        Err(StoreError::KeyMissing)
    ));
}

#[test]
fn tampering_every_byte_position_is_rejected() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x66)).expect("open");
    let value = sample("tamper me");
    store.save(&value).expect("save");

    let good = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    assert!(good.len() > 80, "record unexpectedly short: {}", good.len());

    // Flip every byte in the record, one at a time: header, nonce, ciphertext, tag.
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        fs::write(dir.path().join(STATE_FILE), &bad).expect("write");
        let result = store.load::<State>();
        assert!(
            matches!(&result, Err(StoreError::Corrupt)),
            "tampered byte {i} was not rejected: {result:?}"
        );
        assert!(!dir.path().join(BACKUP_FILE).exists());
    }

    // Truncate at every short length (empty, partial header, partial nonce, missing
    // tag) and at a sample of longer lengths.
    let long_samples = [
        good.len() / 2,
        good.len() - 17,
        good.len() - 16,
        good.len() - 1,
    ];
    let lengths = (0..MIN_RECORD_LEN).chain(long_samples);
    for len in lengths {
        fs::write(dir.path().join(STATE_FILE), &good[..len]).expect("write");
        assert!(
            matches!(store.load::<State>(), Err(StoreError::Corrupt)),
            "truncation to {len} was not rejected"
        );
    }

    // Appending a byte must fail authentication too.
    let mut extended = good.clone();
    extended.push(0xAA);
    fs::write(dir.path().join(STATE_FILE), &extended).expect("write");
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));

    // The untampered record still loads.
    fs::write(dir.path().join(STATE_FILE), &good).expect("write");
    assert_eq!(store.load::<State>().expect("load"), Some(value));
}

#[test]
fn corrupt_primary_recovers_from_backup_and_restores_it() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x77)).expect("open");
    let v1 = sample("generation one");
    let v2 = sample("generation two");
    store.save(&v1).expect("save v1");
    let v1_bytes = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    store.save(&v2).expect("save v2");
    assert_eq!(
        fs::read(dir.path().join(BACKUP_FILE)).expect("state.bak"),
        v1_bytes
    );

    // Tampered primary -> backup is returned and put back as the primary.
    let mut bad = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    bad[0] ^= 0xFF;
    fs::write(dir.path().join(STATE_FILE), &bad).expect("write");
    assert_eq!(store.load::<State>().expect("load"), Some(v1.clone()));
    assert_eq!(
        fs::read(dir.path().join(STATE_FILE)).expect("state.bin"),
        v1_bytes
    );

    // The restored primary is self-sufficient: removing the backup still loads.
    fs::remove_file(dir.path().join(BACKUP_FILE)).expect("remove backup");
    assert_eq!(store.load::<State>().expect("load"), Some(v1.clone()));

    // Truncated primary -> same recovery.
    store.save(&v2).expect("save v2");
    fs::write(
        dir.path().join(STATE_FILE),
        &fs::read(dir.path().join(STATE_FILE)).expect("state.bin")[..12],
    )
    .expect("write");
    assert_eq!(store.load::<State>().expect("load"), Some(v1.clone()));
    assert_eq!(
        fs::read(dir.path().join(STATE_FILE)).expect("state.bin"),
        v1_bytes
    );

    // Primary deleted, backup intact -> backup is returned and restored.
    store.save(&v2).expect("save v2");
    fs::remove_file(dir.path().join(STATE_FILE)).expect("remove primary");
    assert_eq!(store.load::<State>().expect("load"), Some(v1.clone()));
    assert_eq!(
        fs::read(dir.path().join(STATE_FILE)).expect("state.bin"),
        v1_bytes
    );
}

#[test]
fn both_primary_and_backup_corrupt_yields_corrupt() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x78)).expect("open");
    store.save(&sample("one")).expect("save");
    store.save(&sample("two")).expect("save");

    // Both corrupt.
    for name in [STATE_FILE, BACKUP_FILE] {
        let mut bytes = fs::read(dir.path().join(name)).expect("read");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        fs::write(dir.path().join(name), &bytes).expect("write");
    }
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));

    // Corrupt primary, no backup.
    fs::remove_file(dir.path().join(BACKUP_FILE)).expect("remove backup");
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));

    // No primary, corrupt backup.
    fs::remove_file(dir.path().join(STATE_FILE)).expect("remove primary");
    fs::write(dir.path().join(BACKUP_FILE), b"garbage").expect("write");
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));

    // Neither file -> a fresh, empty store.
    fs::remove_file(dir.path().join(BACKUP_FILE)).expect("remove backup");
    assert_eq!(store.load::<State>().expect("load"), None);

    // An authentic record whose JSON does not match the requested type is rejected
    // (and with no usable backup, reported as Corrupt).
    store.save(&"not a State").expect("save other type");
    assert!(matches!(store.load::<State>(), Err(StoreError::Corrupt)));
    assert_eq!(
        store.load::<String>().expect("load string"),
        Some("not a State".to_owned())
    );
}

#[test]
fn unreadable_primary_is_io_error_and_keeps_key() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0x91)).expect("open");
    store.save(&sample("v1")).expect("save");
    drop(store);

    // Replace the primary file with a directory so reading it fails with a real
    // I/O error rather than "not found" or a decrypt failure.
    fs::remove_file(dir.path().join(STATE_FILE)).expect("remove state.bin");
    fs::create_dir(dir.path().join(STATE_FILE)).expect("dir at state.bin");

    let reopened = EncryptedStore::open(dir.path(), &TestWrap::new(0x91)).expect("reopen");
    match reopened.load::<State>() {
        Err(StoreError::Io(_)) => {}
        other => panic!("expected Io error, got {other:?}"),
    }
    assert!(
        dir.path().join(KEY_FILE).exists(),
        "transient read error must not be reported as corruption"
    );
}

#[test]
fn reset_removes_all_store_files_and_reopen_makes_new_key() {
    let dir = TempDir::new().expect("tempdir");
    let wrap1 = TestWrap::new(0x88);
    let old_key;
    {
        let store = EncryptedStore::open(dir.path(), &wrap1).expect("open");
        old_key = wrap1.wrapped_key();
        store.save(&sample("one")).expect("save");
        store.save(&sample("two")).expect("save");
    }
    assert_eq!(names(dir.path()), vec![KEY_FILE, BACKUP_FILE, STATE_FILE]);

    fs::write(dir.path().join(".sot-tmp-stale"), b"leftover").expect("write temp");
    fs::write(dir.path().join("unrelated.txt"), b"keep me").expect("write unrelated");

    EncryptedStore::reset(dir.path()).expect("reset");
    assert_eq!(names(dir.path()), vec!["unrelated.txt"]);
    // Idempotent.
    EncryptedStore::reset(dir.path()).expect("reset again");
    assert_eq!(names(dir.path()), vec!["unrelated.txt"]);

    // Resetting a directory that does not exist is fine.
    let missing = dir.path().join("does-not-exist");
    EncryptedStore::reset(&missing).expect("reset missing");
    assert!(!missing.exists());

    // Reopen initialises a brand-new key and an empty state.
    let wrap2 = TestWrap::new(0x88);
    let store = EncryptedStore::open(dir.path(), &wrap2).expect("reopen");
    assert_eq!(wrap2.wrap_calls(), 1);
    assert_eq!(wrap2.unwrap_calls(), 0);
    let new_key = wrap2.wrapped_key();
    assert_eq!(new_key.len(), 32);
    assert_ne!(new_key, old_key);
    assert_eq!(store.load::<State>().expect("load"), None);
    store.save(&sample("fresh")).expect("save");
    assert_eq!(store.load::<State>().expect("load"), Some(sample("fresh")));
}

#[test]
fn plaintext_and_key_never_appear_in_store_files() {
    let dir = TempDir::new().expect("tempdir");
    let wrap = TestWrap::new(0x99);
    let store = EncryptedStore::open(dir.path(), &wrap).expect("open");
    let key = wrap.wrapped_key();

    const SECRET: &str = "S3CR3T-tracked-domain.example.invalid";
    const NOTE: &str = "note-that-must-not-leak";
    let value = State {
        schema: 7,
        totals: vec![Usage {
            key: SECRET.to_owned(),
            seconds: 1_234,
        }],
        note: NOTE.to_owned(),
    };

    let plaintext = serde_json::to_vec(&value).expect("json");
    assert!(contains(&plaintext, SECRET.as_bytes()));
    assert!(contains(&plaintext, NOTE.as_bytes()));

    store.save(&value).expect("save 1");
    store.save(&value).expect("save 2"); // primary and backup both hold ciphertext
    assert_eq!(names(dir.path()), vec![KEY_FILE, BACKUP_FILE, STATE_FILE]);

    for name in [STATE_FILE, BACKUP_FILE, KEY_FILE] {
        let bytes = fs::read(dir.path().join(name)).expect("read");
        for needle in [
            SECRET.as_bytes(),
            NOTE.as_bytes(),
            b"\"totals\"".as_slice(),
            b"\"schema\"".as_slice(),
            b"example.com".as_slice(),
            &key[..],
        ] {
            assert!(
                !contains(&bytes, needle),
                "{name} leaks {:?}",
                String::from_utf8_lossy(needle)
            );
        }
    }

    // Format is header + nonce + ciphertext + tag, with no extra metadata.
    let state = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    assert!(state.starts_with(MAGIC));
    assert_eq!(
        state.len(),
        HEADER_LEN + NONCE_LEN + plaintext.len() + TAG_LEN
    );
    assert_eq!(
        store.load::<State>().expect("load"),
        Some(value),
        "ciphertext must still decrypt"
    );
}

#[test]
fn nonces_are_unique_across_repeated_saves() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xAA)).expect("open");
    let value = sample("same value every time");

    let mut nonces = HashSet::new();
    let mut records = HashSet::new();
    for i in 0..12 {
        store.save(&value).expect("save");
        let bytes = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
        let nonce = bytes[HEADER_LEN..HEADER_LEN + NONCE_LEN].to_vec();
        assert!(nonces.insert(nonce), "nonce reused on save {i}");
        assert!(records.insert(bytes), "record repeated on save {i}");
    }
    assert_eq!(nonces.len(), 12);
    assert_eq!(store.load::<State>().expect("load"), Some(value));
}

#[test]
fn wrap_failure_propagates_and_leaves_no_files() {
    let dir = TempDir::new().expect("tempdir");
    let wrap = TestWrap::failing_wrap();
    let err = EncryptedStore::open(dir.path(), &wrap).expect_err("must fail");
    assert!(
        matches!(&err, StoreError::KeyUnwrap(msg) if msg == "wrap boom"),
        "wrap error was not propagated as-is: {err:?}"
    );
    assert_eq!(wrap.wrap_calls(), 1);
    assert_eq!(wrap.unwrap_calls(), 0);
    assert!(names(dir.path()).is_empty());

    // The directory is still usable once wrapping works.
    let good = TestWrap::new(0xAB);
    let store = EncryptedStore::open(dir.path(), &good).expect("open");
    store.save(&sample("ok")).expect("save");
    assert_eq!(store.load::<State>().expect("load"), Some(sample("ok")));
}

#[test]
fn unwrap_and_wrap_edge_cases_return_errors_without_panicking() {
    let dir = TempDir::new().expect("tempdir");
    {
        let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xAC)).expect("open");
        store.save(&sample("x")).expect("save");
    }

    // KeyWrap returns an arbitrary error from unwrap: surfaced as KeyUnwrap.
    let wrap = TestWrap::failing_unwrap();
    let err = EncryptedStore::open(dir.path(), &wrap).expect_err("must fail");
    assert!(
        matches!(&err, StoreError::KeyUnwrap(msg) if msg.contains("dpapi unavailable")),
        "unexpected error: {err:?}"
    );
    assert_eq!(wrap.unwrap_calls(), 1);

    // Unwrap returns the wrong length.
    for len in [0usize, 1, 16, 31, 33, 64] {
        let wrap = TestWrap::new(0xAC).with_unwrap_result(vec![0u8; len]);
        let err = EncryptedStore::open(dir.path(), &wrap).expect_err("must fail");
        assert!(
            matches!(err, StoreError::InvalidKey),
            "length {len} should be InvalidKey, got {err:?}"
        );
    }

    // key.blob is garbage or truncated: the KeyWrap impl rejects it.
    for garbage in [&b""[..], &b"\x00"[..], &b"not a wrapped key"[..]] {
        fs::write(dir.path().join(KEY_FILE), garbage).expect("write key.blob");
        let wrap = TestWrap::new(0xAC);
        let err = EncryptedStore::open(dir.path(), &wrap).expect_err("must fail");
        assert!(
            matches!(err, StoreError::KeyUnwrap(_)),
            "garbage key blob should be KeyUnwrap, got {err:?}"
        );
    }

    // wrap returning an empty blob is rejected and writes nothing.
    let dir2 = TempDir::new().expect("tempdir");
    let wrap = TestWrap::new(0x00).with_wrap_result(Vec::new());
    let err = EncryptedStore::open(dir2.path(), &wrap).expect_err("must fail");
    assert!(matches!(err, StoreError::KeyUnwrap(_)), "got {err:?}");
    assert!(names(dir2.path()).is_empty());

    // wrap returning a blob that later unwraps to the wrong length is caught on open.
    let dir3 = TempDir::new().expect("tempdir");
    let wrap = TestWrap::new(0x00).with_wrap_result(vec![1, 2, 3]);
    drop(EncryptedStore::open(dir3.path(), &wrap).expect("open"));
    let wrap = TestWrap::new(0x00).with_unwrap_result(vec![1, 2, 3]);
    assert!(matches!(
        EncryptedStore::open(dir3.path(), &wrap),
        Err(StoreError::InvalidKey)
    ));
}

#[test]
fn serialization_failure_leaves_existing_state_untouched() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xAD)).expect("open");

    // serde_json rejects non-string map keys.
    let mut bad: HashMap<(u8, u8), &str> = HashMap::new();
    bad.insert((1, 2), "value");
    let err = store.save(&bad).expect_err("must fail");
    assert!(matches!(err, StoreError::Serde(_)), "got {err:?}");
    assert_eq!(names(dir.path()), vec![KEY_FILE]);
    assert_eq!(store.load::<State>().expect("load"), None);

    let value = sample("good");
    store.save(&value).expect("save");
    let before = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    let err = store.save(&bad).expect_err("must fail");
    assert!(matches!(err, StoreError::Serde(_)), "got {err:?}");
    assert_eq!(
        fs::read(dir.path().join(STATE_FILE)).expect("state.bin"),
        before
    );
    assert_eq!(store.load::<State>().expect("load"), Some(value));
}

#[test]
fn large_payload_roundtrip_smoke() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xAE)).expect("open");
    let totals: Vec<Usage> = (0..4_000u64)
        .map(|i| Usage {
            key: format!("domain-{i:05}.example"),
            seconds: i * 7,
        })
        .collect();
    let value = State {
        schema: 1,
        totals,
        note: "x".repeat(64 * 1024),
    };
    let json_len = serde_json::to_vec(&value).expect("json").len();
    assert!(json_len > 200 * 1024, "payload only {json_len} bytes");

    let started = Instant::now();
    store.save(&value).expect("save");
    let loaded = store.load::<State>().expect("load").expect("some");
    let elapsed = started.elapsed();

    assert_eq!(loaded, value);
    // Generous sanity bound; normally a few milliseconds even in debug builds.
    assert!(elapsed.as_secs() < 10, "save+load took {elapsed:?}");
}

#[test]
fn stale_temp_files_are_cleaned_on_open_and_save() {
    let dir = TempDir::new().expect("tempdir");
    fs::write(dir.path().join(".sot-tmp-stale"), b"leftover").expect("write");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xAF)).expect("open");
    assert_eq!(names(dir.path()), vec![KEY_FILE]);

    fs::write(dir.path().join(".sot-tmp-stale-2"), b"leftover").expect("write");
    store.save(&sample("x")).expect("save");
    assert_eq!(names(dir.path()), vec![KEY_FILE, STATE_FILE]);
}

#[test]
fn corrupt_primary_does_not_overwrite_valid_backup() {
    let dir = TempDir::new().expect("tempdir");
    let store = EncryptedStore::open(dir.path(), &TestWrap::new(0xB0)).expect("open");
    let v1 = sample("v1");
    let v2 = sample("v2");
    let v3 = sample("v3");

    store.save(&v1).expect("save v1");
    let v1_bytes = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    store.save(&v2).expect("save v2");

    // Corrupt the primary, then save without loading first.
    let mut corrupt = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    corrupt[HEADER_LEN + 3] ^= 0xFF;
    fs::write(dir.path().join(STATE_FILE), &corrupt).expect("write");
    store.save(&v3).expect("save v3");

    assert_eq!(store.load::<State>().expect("load"), Some(v3));
    assert_eq!(
        fs::read(dir.path().join(BACKUP_FILE)).expect("state.bak"),
        v1_bytes,
        "corrupt primary must not replace the last good backup"
    );

    // If the new primary is damaged later, the preserved backup still recovers.
    let mut bad = fs::read(dir.path().join(STATE_FILE)).expect("state.bin");
    bad[0] ^= 0xFF;
    fs::write(dir.path().join(STATE_FILE), &bad).expect("write");
    assert_eq!(store.load::<State>().expect("load"), Some(v1));
}
