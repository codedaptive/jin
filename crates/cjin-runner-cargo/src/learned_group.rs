use cjin_rows::Row;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;

pub(super) fn learned_group(run: &mut TestRun, root: &str, new: &BTreeSet<String>,
    mut inputs: impl FnMut(&str) -> Result<Vec<Row>, RunError>) -> Result<(), RunError> {
    let mut rows = Vec::new();
    for program in new {
        rows.extend(inputs(program)?);
    }
    built_from(run, root, rows);
    Ok(())
}

fn built_from(run: &mut TestRun, root: &str, rows: Vec<Row>) {
    if rows.is_empty() {
        return;
    }
    let (name, mut members) = run.group.take().map(|(name, _, members)| (name, members))
        .unwrap_or_else(|| (cjin_rows::build_group(&format!("cargo:{root}")), Vec::new()));
    members.extend(rows);
    members.sort();
    members.dedup();
    let row = cjin_rows::group_row(&name, &members);
    run.rows.retain(|r| !(r.kind == row.kind && r.name == name));
    run.rows.push(row.clone());
    run.rows.sort();
    run.group = Some((name, row.hash, members));
}

#[cfg(test)]
#[path = "learned_group_tests.rs"]
mod tests;
