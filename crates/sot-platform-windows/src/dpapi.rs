//! User-scope DPAPI helpers for the encrypted store.
//!
//! Both calls pass `CRYPTPROTECT_UI_FORBIDDEN` and never
//! `CRYPTPROTECT_LOCAL_MACHINE`, so blobs are bound to the current user and no
//! prompt can ever appear. Output buffers are copied into owned `Vec<u8>`s and
//! released with `LocalFree`. Entropy is optional; when supplied it must match
//! exactly on unprotect.

use core::ffi::c_void;
use core::ptr;

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use windows::core::PCWSTR;

use crate::error::PlatformError;

fn input_blob(data: &[u8], what: &'static str) -> Result<CRYPT_INTEGER_BLOB, PlatformError> {
    let cb_data = u32::try_from(data.len()).map_err(|_| PlatformError::InvalidInput(what))?;
    Ok(CRYPT_INTEGER_BLOB {
        cbData: cb_data,
        // DPAPI only reads through this pointer for the duration of the call.
        pbData: data.as_ptr().cast_mut(),
    })
}

/// Copies the DPAPI-allocated output into a `Vec<u8>` and frees the original.
fn take_output(output: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    let mut plain = Vec::new();
    if !output.pbData.is_null() {
        let len = output.cbData as usize;
        if len > 0 {
            // SAFETY: on success DPAPI returns `cbData` initialized bytes at
            // `pbData`; the slice is copied before the allocation is freed.
            plain = unsafe { core::slice::from_raw_parts(output.pbData, len) }.to_vec();
            // Scrub the DPAPI-owned buffer before freeing it: LocalFree does not
            // zero memory, so a plaintext copy would otherwise linger on the heap.
            for index in 0..len {
                // SAFETY: `index < cbData` and `pbData` points to `cbData` writable
                // bytes owned by us until LocalFree below.
                unsafe { output.pbData.add(index).write_volatile(0) };
            }
        }
        // SAFETY: `pbData` was allocated by CryptProtectData/CryptUnprotectData
        // with LocalAlloc and is freed exactly once here.
        unsafe { LocalFree(Some(HLOCAL(output.pbData.cast::<c_void>()))) };
    }
    plain
}

/// Encrypts `plaintext` for the current user with optional extra `entropy`.
/// Fails for inputs larger than 4 GiB-1 bytes.
pub fn dpapi_protect(plaintext: &[u8], entropy: Option<&[u8]>) -> Result<Vec<u8>, PlatformError> {
    let input = input_blob(plaintext, "plaintext too large for DPAPI")?;
    let entropy_blob = match entropy {
        Some(bytes) => Some(input_blob(bytes, "entropy too large for DPAPI")?),
        None => None,
    };
    let entropy_ptr = entropy_blob
        .as_ref()
        .map_or(ptr::null(), |blob| blob as *const CRYPT_INTEGER_BLOB);
    let mut output = CRYPT_INTEGER_BLOB::default();

    // SAFETY: `input` and the optional `entropy_blob` are valid for the call;
    // `output` is a valid out pointer. User scope (no LOCAL_MACHINE flag),
    // UI forbidden; description and prompt structs are not requested.
    unsafe {
        CryptProtectData(
            &input,
            PCWSTR::null(),
            (!entropy_ptr.is_null()).then_some(entropy_ptr),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    }?;
    Ok(take_output(output))
}

/// Decrypts a blob produced by [`dpapi_protect`] for the current user. The same
/// `entropy` bytes (or absence) must be supplied. Tampered, foreign-user or
/// mismatched-entropy blobs fail with an error, never partial output.
pub fn dpapi_unprotect(blob: &[u8], entropy: Option<&[u8]>) -> Result<Vec<u8>, PlatformError> {
    if blob.is_empty() {
        return Err(PlatformError::InvalidInput("DPAPI blob is empty"));
    }
    let input = input_blob(blob, "blob too large for DPAPI")?;
    let entropy_blob = match entropy {
        Some(bytes) => Some(input_blob(bytes, "entropy too large for DPAPI")?),
        None => None,
    };
    let entropy_ptr = entropy_blob
        .as_ref()
        .map_or(ptr::null(), |blob| blob as *const CRYPT_INTEGER_BLOB);
    let mut output = CRYPT_INTEGER_BLOB::default();

    // SAFETY: as in `dpapi_protect`; no description pointer is requested so
    // no description allocation needs freeing. UI forbidden, user scope only.
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            (!entropy_ptr.is_null()).then_some(entropy_ptr),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
    }?;
    Ok(take_output(output))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: [u8; 32] = [
        0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed, 0xfe,
        0x0f, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee,
        0xff, 0x00,
    ];

    #[test]
    fn round_trip_without_entropy() {
        let blob = dpapi_protect(&KEY, None).expect("protect");
        assert!(blob.len() > KEY.len());
        assert_ne!(&blob[..], &KEY[..]);
        let plain = dpapi_unprotect(&blob, None).expect("unprotect");
        assert_eq!(plain, KEY);
    }

    #[test]
    fn round_trip_with_entropy_and_arbitrary_payload() {
        let payload: Vec<u8> = (0..=255u8).cycle().take(4096).collect();
        let entropy = b"StillOnTask.store.v1";
        let blob = dpapi_protect(&payload, Some(entropy)).expect("protect");
        assert_eq!(
            dpapi_unprotect(&blob, Some(entropy)).expect("unprotect"),
            payload
        );
    }

    #[test]
    fn tampered_blob_is_rejected() {
        let blob = dpapi_protect(&KEY, None).expect("protect");
        let mut tampered = blob.clone();
        let middle = tampered.len() / 2;
        tampered[middle] ^= 0xff;
        assert!(dpapi_unprotect(&tampered, None).is_err());

        let mut truncated = blob.clone();
        truncated.truncate(blob.len() - 1);
        assert!(dpapi_unprotect(&truncated, None).is_err());

        let mut header = blob.clone();
        header[0] ^= 0x01;
        assert!(dpapi_unprotect(&header, None).is_err());
    }

    #[test]
    fn entropy_mismatch_and_missing_entropy_are_rejected() {
        let blob = dpapi_protect(&KEY, Some(b"entropy-a")).expect("protect");
        assert!(dpapi_unprotect(&blob, Some(b"entropy-b")).is_err());
        assert!(dpapi_unprotect(&blob, None).is_err());
        assert!(dpapi_unprotect(&blob, Some(b"entropy-a")).is_ok());

        let no_entropy_blob = dpapi_protect(&KEY, None).expect("protect");
        assert!(dpapi_unprotect(&no_entropy_blob, Some(b"entropy-a")).is_err());
    }

    #[test]
    fn empty_or_garbage_input_is_rejected() {
        assert!(matches!(
            dpapi_unprotect(&[], None),
            Err(PlatformError::InvalidInput(_))
        ));
        assert!(dpapi_unprotect(b"not a dpapi blob", None).is_err());
    }

    #[test]
    fn fresh_challenge_produces_different_ciphertext() {
        // DPAPI salts each call, so identical plaintext yields distinct blobs.
        let a = dpapi_protect(&KEY, None).expect("protect a");
        let b = dpapi_protect(&KEY, None).expect("protect b");
        assert_ne!(a, b);
        assert_eq!(dpapi_unprotect(&a, None).expect("a"), KEY);
        assert_eq!(dpapi_unprotect(&b, None).expect("b"), KEY);
    }
}
