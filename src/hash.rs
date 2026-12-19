use sha2::{Digest as _, Sha256};

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq, Hash)]
pub struct FileHash([u8; 32]);

impl From<[u8; 32]> for FileHash {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl FileHash {
    /// Hash the bytes.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let hash: [u8; 32] = Sha256::digest(bytes).into();
        Self(hash)
    }
}
