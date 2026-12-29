use cjin_rows::Row;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;

pub(super) fn learned_group(run: &mut TestRun, root: &str, new: &BTreeSet<String>,
    mut inputs: impl FnMut(&str) -> Result<Option<Vec<Row>>, RunError>, cover: impl FnOnce() -> Result<Vec<Row>, RunError>,
) -> Result<BTreeSet<String>, RunError> {
    let mut rows = Vec::new();
    let mut untold = BTreeSet::new();
    for program in new {
        if let Some(inputs) = inputs(program)? {
            rows.extend(inputs);
        } else {
            untold.insert(program.clone());
        }
    }
    if !untold.is_empty() {
        rows.extend(cover()?);
    }
    built_from(run, root, rows);
    Ok(untold)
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
