//! Gathering the feedback for one `prove`.

use super::report::Ran;
use super::{feedback, Feedback, Looked};
use crate::context::Context;
use crate::discover::{TestCase, TestKind};
use crate::store::{all_registrations, save_feedback};
use ccsrv_db::Db;
use std::collections::BTreeMap;

/// How many current tests each cargo package root has (a micro-lib holds at most 50).
pub fn tests_per_package(tests: &[TestCase]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for case in tests {
        if let TestKind::Cargo { root, .. } = &case.kind {
            *counts.entry(root.clone()).or_insert(0) += 1;
        }
    }
    counts
}

/// The feedback on the tests that ran, each kind stored once as a finding.
pub fn ran_feedback(ctx: &Context, db: &Db, ran: &[Ran], per_package: &BTreeMap<String, usize>) -> Result<Vec<Feedback>, String> {
    let looked: Vec<Looked> = ran
        .iter()
        .map(|r| Looked { id: &r.case.id, rows: &r.rows, duration_ms: r.duration_ms, why: &r.why, pytest: matches!(r.case.kind, TestKind::Pytest { .. }) })
        .collect();
    let roots: Vec<(&str, &str)> = ran.iter().filter_map(|r| cargo_root(&r.case)).collect();
    store(db, with_deep(ctx, &roots, feedback(&looked, "ran", per_package, &ctx.repo.top, ctx.config.feedback.recommendations)))
}

/// The feedback on tests that would run (a limit refusal, `--plan`), from their stored registrations.
pub fn planned_feedback(ctx: &Context, db: &Db, to_run: &[(TestCase, Vec<String>)], per_package: &BTreeMap<String, usize>) -> Result<Vec<Feedback>, String> {
    let regs = all_registrations(db)?;
    let groups = crate::store::all_groups(db)?;
    let expanded: std::collections::HashMap<String, Vec<crate::rows::Row>> = to_run
        .iter()
        .filter_map(|(case, _)| regs.by_test.get(&case.id).and_then(|r| r.values().max_by_key(|rows| rows.len())).map(|rows| (case.id.clone(), crate::rows::expand_groups(rows, &groups))))
        .collect();
    let empty = Vec::new();
    let looked: Vec<Looked> = to_run
        .iter()
        .map(|(case, why)| {
            let rows = expanded.get(&case.id).unwrap_or(&empty);
            let duration_ms = *regs.duration_ms.get(&case.id).unwrap_or(&0);
            Looked { id: &case.id, rows, duration_ms, why, pytest: matches!(case.kind, TestKind::Pytest { .. }) }
        })
        .collect();
    let roots: Vec<(&str, &str)> = to_run.iter().filter_map(|(case, _)| cargo_root(case)).collect();
    store(db, with_deep(ctx, &roots, feedback(&looked, "would run", per_package, &ctx.repo.top, ctx.config.feedback.recommendations)))
}

/// The code slop warnings first, then the other kinds.
fn with_deep(ctx: &Context, roots: &[(&str, &str)], rest: Vec<Feedback>) -> Vec<Feedback> {
    let mut all = super::deep::deep_feedback(ctx, roots, &ctx.config.feedback);
    all.extend(rest);
    all
}

/// A cargo test's id and package root.
fn cargo_root(case: &TestCase) -> Option<(&str, &str)> {
    match &case.kind {
        TestKind::Cargo { root, .. } => Some((case.id.as_str(), root.as_str())),
        _ => None,
    }
}

fn store(db: &Db, found: Vec<Feedback>) -> Result<Vec<Feedback>, String> {
    for f in &found {
        save_feedback(db, &f.kind, &f.tests, &f.text())?;
    }
    Ok(found)
}
