use std::hash::{Hash, Hasher};
use std::path::Path;

pub(super) fn fingerprint(bytes: &[u8]) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    hash.finish()
}
pub(crate) fn file_version(path: &Path) -> Option<u64> {
    std::fs::read(path).ok().map(|bytes| fingerprint(&bytes))
}
