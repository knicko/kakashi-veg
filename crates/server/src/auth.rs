// JWT authentication middleware
// TODO: Phase 1 — password login, token verification

use sha2::{Sha256, Digest};

pub fn hash_password(password: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(password.as_bytes());
    let result = hasher.finalize();
    format!("user_{}", hex::encode(&result[..12]))
}
