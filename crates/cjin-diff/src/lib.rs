//! Matching and hashing registrations.
use cjin_rows::{registration_key, Row, GROUP};
use std::collections::HashMap;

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
