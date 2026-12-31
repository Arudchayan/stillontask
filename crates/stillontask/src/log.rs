//! Optional append-only diagnostic log shared with the bridge thread.
//!
//! Log lines are code-only: no domains, URLs, window titles or payloads. I/O
//! errors and a poisoned lock are ignored so logging can never take the tray
//! down.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Cloneable handle to the log file; disabled when opened with `None` or when
/// the file cannot be opened.
#[derive(Clone, Default)]
pub struct Logger {
    file: Option<Arc<Mutex<File>>>,
}

impl Logger {
    /// Opens `path` for appending. A missing path or an open failure disables
    /// logging silently.
    pub fn open(path: Option<PathBuf>) -> Self {
        let file =
            path.and_then(|path| OpenOptions::new().create(true).append(true).open(path).ok());
        Self {
            file: file.map(|file| Arc::new(Mutex::new(file))),
        }
    }

    /// True when lines are being written to a file.
    pub fn enabled(&self) -> bool {
        self.file.is_some()
    }

    /// Appends one line and flushes it.
    pub fn line(&self, line: &str) {
        let Some(file) = &self.file else {
            return;
        };
        let mut file = file.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }

    /// Flushes buffered bytes (best effort).
    pub fn flush(&self) {
        let Some(file) = &self.file else {
            return;
        };
        let mut file = file.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let _ = file.flush();
    }
}
