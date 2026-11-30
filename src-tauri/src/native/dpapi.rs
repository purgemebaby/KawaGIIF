/* Windows DPAPI: encrypts bytes so only the same Windows user on the same PC can read them back. Used for the Discord
refresh token, which would otherwise sit in plain text in the app data folder. */
use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
};

/** Copies out a blob DPAPI allocated, then frees it with `LocalFree` as the API asks. */
fn take_blob(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    // SAFETY: DPAPI wrote `cbData` bytes at `pbData`, valid until the `LocalFree` below.
    let bytes = unsafe { std::slice::from_raw_parts(blob.pbData, blob.cbData as usize) }.to_vec();
    unsafe { LocalFree(Some(HLOCAL(blob.pbData.cast()))) };
    bytes
}

fn blob_of(data: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr().cast_mut() }
}

pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob_of(data);
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: `input` points at `data`, which outlives the call; DPAPI only reads it.
    unsafe { CryptProtectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output) }.ok()?;
    Some(take_blob(output))
}

pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    let input = blob_of(data);
    let mut output = CRYPT_INTEGER_BLOB::default();
    // SAFETY: as in `protect`.
    unsafe { CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output) }.ok()?;
    Some(take_blob(output))
}



#[cfg(test)]
mod tests {
    #[test]
    fn round_trip() {
        let secret = b"refresh-token-123";
        let sealed = super::protect(secret).expect("protect");
        assert_ne!(sealed.as_slice(), secret);
        assert_eq!(super::unprotect(&sealed).expect("unprotect"), secret);
        assert!(super::unprotect(b"not dpapi").is_none());
    }
}
