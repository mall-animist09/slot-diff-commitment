// src/lib.rs

use sha2::{Digest, Sha256}; // or whatever hash your project uses

/// Existing single-slot commitment function (example).
/// Adjust the name/signature to match your real one.
pub fn commit_single(slot_a: u64, slot_b: u64) -> [u8; 32] {
    let diff = slot_b
        .checked_sub(slot_a)
        .expect("slot_b must be >= slot_a for diff");
    let mut hasher = Sha256::new();
    hasher.update(slot_a.to_le_bytes());
    hasher.update(slot_b.to_le_bytes());
    hasher.update(diff.to_le_bytes());
    let out = hasher.finalize();
    out.into()
}

/// NEW: compute a single commitment over a batch of slot pairs.
///
/// `pairs` is a slice of (slot_a, slot_b).
/// You can decide how to handle empty input:
/// - return [0u8; 32]
/// - or panic / return Result
pub fn commit_batch(pairs: &[(u64, u64)]) -> [u8; 32] {
    let mut hasher = Sha256::new();

    for (slot_a, slot_b) in pairs {
        let diff = slot_b
            .checked_sub(*slot_a)
            .expect("slot_b must be >= slot_a for diff");
        hasher.update(slot_a.to_le_bytes());
        hasher.update(slot_b.to_le_bytes());
        hasher.update(diff.to_le_bytes());
    }

    let out = hasher.finalize();
    out.into()
}
