//! Hex helpers over honest-core digests.

use honest_core::sha256::hex;
use honest_core::{Digest, Sha256};

/// Lower-case hex of a digest.
pub fn digest_hex(d: &Digest) -> String {
    String::from_utf8(hex(d).to_vec()).expect("hex bytes are ASCII")
}

/// SHA-256 of `bytes`.
pub fn sha256(bytes: &[u8]) -> Digest {
    Sha256::digest_parts(&[bytes])
}

/// Lower-case hex SHA-256 of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    digest_hex(&sha256(bytes))
}
