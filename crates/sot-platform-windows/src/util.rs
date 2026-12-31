/// Encodes `s` as a NUL-terminated UTF-16 buffer for `PCWSTR` arguments.
pub(crate) fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}
