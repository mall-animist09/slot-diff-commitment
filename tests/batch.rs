// tests/batch.rs

use slot_diff_commitment::{commit_single, commit_batch};

#[test]
fn batch_of_one_matches_single() {
    let a = 10;
    let b = 20;
    let single = commit_single(a, b);
    let batch = commit_batch(&[(a, b)]);
    assert_eq!(single, batch, "batch-of-one should match single commit");
}

#[test]
fn empty_batch_is_deterministic() {
    let batch = commit_batch(&[]);
    // Decide your policy: check exact value or just that it's stable
    assert_eq!(batch, commit_batch(&[]));
}
