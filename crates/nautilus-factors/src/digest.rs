//! SHA-256 digests.

use sha2::{Digest, Sha256};
use std::fmt::Write;

/// Returns `"sha256:"` followed by the lowercase hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut s = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        write!(s, "{b:02x}").expect("writing to a String cannot fail");
    }
    s
}
