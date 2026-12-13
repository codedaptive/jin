//! A registration's rows with its group rows opened.

use super::{Evaluator, Row, GROUP};
use std::collections::HashMap;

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
pub fn changed_members<'a>(rows: &'a [Row], groups: &HashMap<(String, String), Vec<Row>>, evaluator: &Evaluator) -> Vec<Row> {
    expand_groups(rows, groups).into_iter().filter(|r| evaluator.current(r) != r.hash).collect()
}
