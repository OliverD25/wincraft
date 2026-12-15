//! Text that must not outlive its use: the master password on its way to
//! `bw`, the session key, a password or 2FA code on its way to the
//! clipboard. It is overwritten when dropped and never printed. This is
//! best effort: a string that grew may have left an older copy behind.

/// Overwrites the text's bytes, then leaves it empty.
pub fn wipe(text: &mut String) {
    let mut bytes = std::mem::take(text).into_bytes();
    wipe_bytes(&mut bytes);
}

/// Overwrites the bytes, then leaves the vector empty.
pub fn wipe_bytes(bytes: &mut Vec<u8>) {
    bytes.iter_mut().for_each(|byte| *byte = 0);
    // Keeps the compiler from dropping the writes as useless.
    std::hint::black_box(&bytes);
    bytes.clear();
}

#[derive(Default, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(text: String) -> Self {
        Self(text)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Clone for Secret {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        wipe(&mut self.0);
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(hidden)")
    }
}
