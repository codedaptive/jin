//! A registration's key.

use super::Row;
use sha2::{Digest, Sha256};

/// The hash of `rows`, sorted and without repeats: two runs that read the same inputs in the same states share
/// a key.
pub fn registration_key(rows: &[Row]) -> String {
    let mut sorted: Vec<&Row> = rows.iter().collect();
    sorted.sort();
    sorted.dedup();
    let mut hasher = Sha256::new();
    for row in sorted {
        for field in [&row.kind, &row.name, &row.hash] {
            hasher.update(field.as_bytes());
            hasher.update([0u8]);
        }
        hasher.update(b"\n");
    }
    hasher.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect()
}
