use core::fmt;

/// Lean error type shared by every adapter in this crate.
///
/// `code` is the HRESULT returned by `windows` helpers or the raw Win32 error
/// code returned by registry APIs; `message` is the system description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    Windows { code: u32, message: String },
    InvalidInput(&'static str),
}

impl PlatformError {
    pub(crate) fn from_win32_code(code: u32, context: &str) -> Self {
        let message =
            windows::core::Error::from(windows::Win32::Foundation::WIN32_ERROR(code)).message();
        Self::Windows {
            code,
            message: format!("{context}: {message}"),
        }
    }

    pub(crate) fn last_error(context: &str) -> Self {
        // SAFETY: GetLastError takes no arguments and always succeeds.
        let code = unsafe { windows::Win32::Foundation::GetLastError() }.0;
        Self::from_win32_code(code, context)
    }
}

impl From<windows::core::Error> for PlatformError {
    fn from(err: windows::core::Error) -> Self {
        Self::Windows {
            code: err.code().0 as u32,
            message: err.message(),
        }
    }
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Windows { code, message } => write!(f, "{message} (0x{code:08X})"),
            Self::InvalidInput(detail) => write!(f, "invalid input: {detail}"),
        }
    }
}

impl std::error::Error for PlatformError {}
