//! Group rows: many rows shared by many tests, stored once.

use super::{Row, GROUP};
use sha2::{Digest, Sha256};

/// One row standing for `members` (a package's whole local compilation graph, shared by every test of the package):
/// its name, and as its hash the digest of the members' hashes. A registration holds this one row; the members are
/// stored once per (name, hash).
pub fn group_row(name: &str, members: &[Row]) -> Row {
    Row::new(GROUP, name, digest(members))
}

/// The digest of `rows`, sorted.
pub fn digest(rows: &[Row]) -> String {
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
