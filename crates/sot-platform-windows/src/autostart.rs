//! Opt-in auto-start through the per-user Run key.
//!
//! Only `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` value `StillOnTask`
//! is read or written. `StartupApproved` is deliberately never touched: its
//! binary format is undocumented, and presence of the Run value is our
//! "user opted in" preference. Nothing here enables auto-start on its own.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ,
    REG_VALUE_TYPE, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::core::PCWSTR;

use crate::error::PlatformError;
use crate::util::wide_null;

/// Registry path of the per-user Run key (relative to `HKEY_CURRENT_USER`).
pub const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Value name owned by StillOnTask.
pub const RUN_VALUE_NAME: &str = "StillOnTask";

/// Builds the Run command line: `"<path>" --autostart`.
/// Surrounding quotes and whitespace on `exe_path` are normalised away.
pub fn build_autostart_command(exe_path: &str) -> String {
    let exe = exe_path.trim().trim_matches('"');
    format!("\"{exe}\" --autostart")
}

struct RegKey(HKEY);

impl Drop for RegKey {
    fn drop(&mut self) {
        // SAFETY: the key handle came from RegOpenKeyExW and is closed once.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

fn open_run_key(sam: REG_SAM_FLAGS) -> Result<RegKey, PlatformError> {
    let path = wide_null(RUN_KEY_PATH);
    let mut key = HKEY(core::ptr::null_mut());
    // SAFETY: `path` is a NUL-terminated string; `key` is a valid out pointer.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(path.as_ptr()),
            Some(0),
            sam,
            &mut key,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(PlatformError::from_win32_code(status.0, "RegOpenKeyExW"));
    }
    Ok(RegKey(key))
}

/// Whether the StillOnTask Run value exists with a non-empty command.
///
/// This reflects our own preference (Run value present), not whether the user
/// disabled the entry in Task Manager's Startup tab.
pub fn is_autostart_enabled() -> Result<bool, PlatformError> {
    let key = open_run_key(KEY_QUERY_VALUE)?;
    let name = wide_null(RUN_VALUE_NAME);
    let mut value_type = REG_VALUE_TYPE(0);
    let mut byte_len = 0u32;
    // SAFETY: null data with a length pointer is the documented size probe.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut byte_len),
        )
    };
    match status {
        ERROR_SUCCESS => {}
        ERROR_FILE_NOT_FOUND => return Ok(false),
        other => return Err(PlatformError::from_win32_code(other.0, "RegQueryValueExW")),
    }
    if value_type != REG_SZ && value_type != REG_EXPAND_SZ || byte_len < 2 {
        return Ok(false);
    }

    let mut words = vec![0u16; (byte_len as usize).div_ceil(2)];
    let mut data_len = byte_len;
    // SAFETY: `words` is writable for `byte_len` bytes; `data_len` is valid.
    let status = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut value_type),
            Some(words.as_mut_ptr().cast::<u8>()),
            Some(&mut data_len),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(PlatformError::from_win32_code(status.0, "RegQueryValueExW"));
    }
    let units = (data_len as usize).min(words.len() * 2) / 2;
    let command = String::from_utf16_lossy(&words[..units]);
    Ok(!command.trim_matches('\0').trim().is_empty())
}

/// Enables or disables auto-start for the current user.
///
/// `enabled = true` writes `"<exe_path>" --autostart` as a `REG_SZ` value;
/// `enabled = false` deletes the value (missing value is not an error).
/// Callers must only pass `true` after explicit user opt-in.
pub fn set_autostart(enabled: bool, exe_path: &str) -> Result<(), PlatformError> {
    if enabled && exe_path.trim().trim_matches('"').is_empty() {
        return Err(PlatformError::InvalidInput("executable path is empty"));
    }
    let key = open_run_key(KEY_SET_VALUE)?;
    let name = wide_null(RUN_VALUE_NAME);

    if enabled {
        let command = build_autostart_command(exe_path);
        let wide = wide_null(&command);
        // SAFETY: `wide` is a NUL-terminated UTF-16 buffer; viewing it as bytes
        // for the duration of the registry call is valid (u16 is plain data).
        let bytes =
            unsafe { core::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2) };
        // SAFETY: `key` is open for writing; `name` is NUL-terminated; `bytes`
        // holds the complete REG_SZ payload including its terminator.
        let status =
            unsafe { RegSetValueExW(key.0, PCWSTR(name.as_ptr()), None, REG_SZ, Some(bytes)) };
        if status != ERROR_SUCCESS {
            return Err(PlatformError::from_win32_code(status.0, "RegSetValueExW"));
        }
        return Ok(());
    }

    // SAFETY: `key` is open for writing and `name` is NUL-terminated.
    let status: WIN32_ERROR = unsafe { RegDeleteValueW(key.0, PCWSTR(name.as_ptr())) };
    match status {
        ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
        other => Err(PlatformError::from_win32_code(other.0, "RegDeleteValueW")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_path_and_appends_autostart_flag() {
        assert_eq!(
            build_autostart_command(
                r"C:\Users\Ada\AppData\Local\Programs\StillOnTask\StillOnTask.exe"
            ),
            r#""C:\Users\Ada\AppData\Local\Programs\StillOnTask\StillOnTask.exe" --autostart"#
        );
    }

    #[test]
    fn command_handles_spaces_and_existing_quotes() {
        assert_eq!(
            build_autostart_command(r"C:\Program Files\Still On Task\StillOnTask.exe"),
            r#""C:\Program Files\Still On Task\StillOnTask.exe" --autostart"#
        );
        assert_eq!(
            build_autostart_command(r#"  "C:\Apps\StillOnTask.exe"  "#),
            r#""C:\Apps\StillOnTask.exe" --autostart"#
        );
    }

    #[test]
    fn enabling_with_empty_path_is_rejected_without_touching_registry() {
        assert!(matches!(
            set_autostart(true, "   "),
            Err(PlatformError::InvalidInput(_))
        ));
        assert!(matches!(
            set_autostart(true, "\"\""),
            Err(PlatformError::InvalidInput(_))
        ));
    }

    #[test]
    fn run_key_location_is_the_per_user_run_key() {
        assert_eq!(
            RUN_KEY_PATH,
            r"Software\Microsoft\Windows\CurrentVersion\Run"
        );
        assert_eq!(RUN_VALUE_NAME, "StillOnTask");
        assert!(!RUN_KEY_PATH.contains("StartupApproved"));
    }

    #[test]
    fn autostart_state_is_readable_on_this_machine() {
        // Read-only probe: no registry writes in tests.
        let enabled = is_autostart_enabled();
        assert!(enabled.is_ok(), "Run key should be readable: {enabled:?}");
    }
}
