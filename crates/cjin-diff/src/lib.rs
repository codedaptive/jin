//! Matching and hashing registrations.
use cjin_rows::{Row, GROUP};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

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

/// One row standing for `members` (a package's whole local compilation graph, shared by every test of the package):
/// its name, and as its hash the digest of the members' hashes. A registration holds this one row; the members are
/// stored once per (name, hash).
pub fn group_row(name: &str, members: &[Row]) -> Row {
    Row::new(GROUP, name, registration_key(members))
}

/// Every row of `rows` whose hash now differs from the stored one: empty when the registration matches.
pub fn diff_rows<'a>(rows: &'a [Row], current: &dyn Fn(&Row) -> String) -> Vec<&'a Row> {
    rows.iter().filter(|row| current(row) != row.hash).collect()
}

/// `rows` with each group row replaced by its stored members (a group whose members are unknown stays as it is).
pub fn expand_groups(rows: &[Row], groups: &HashMap<(String, String), Vec<Row>>) -> Vec<Row> {
    let mut out = Vec::new();
    for row in rows {
        match groups.get(&(row.name.clone(), row.hash.clone())) {
            Some(members) if row.kind == GROUP => out.extend(members.iter().cloned()),
            _ => out.push(row.clone()),
        }
    }
    out
}

/// The rows of `rows` that changed, a changed group named by its changed members.
pub fn changed_members(rows: &[Row], groups: &HashMap<(String, String), Vec<Row>>, current: &dyn Fn(&Row) -> String) -> Vec<Row> {
    expand_groups(rows, groups).into_iter().filter(|r| current(r) != r.hash).collect()
}
/// Recomputes a group from its recorded members. An unknown group cannot match.
pub fn current_hash(row: &Row, groups: &HashMap<(String, String), Vec<Row>>, current: &dyn Fn(&Row) -> String) -> String {
    if row.kind != GROUP {
        return current(row);
    }
    match groups.get(&(row.name.clone(), row.hash.clone())) {
        Some(members) => registration_key(
            &members.iter().map(|m| Row::new(&m.kind, &m.name, current_hash(m, groups, current))).collect::<Vec<_>>(),
        ),
        None => "?".into(),
    }
}
