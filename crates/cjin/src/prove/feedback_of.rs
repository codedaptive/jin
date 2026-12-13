//! Gathering the feedback for one `prove`.

use cjin_cases::{TestCase, TestKind};
use cjin_execution::Context;
use cjin_feedback::{feedback, Looked};
use cjin_report::{Feedback, Ran};
use cjin_runner_cargo::Cargo;
use cjin_store::*;

use std::collections::BTreeMap;

/// The feedback on the tests that ran, each kind stored once as a finding.
pub(crate) fn ran_feedback(
    cargo: &Cargo,
    ctx: &Context,
    db: &dyn Store,
    ran: &[Ran],
    per_package: &BTreeMap<String, usize>,
) -> Result<Vec<Feedback>, String> {
    let looked: Vec<Looked> = ran
        .iter()
        .map(|r| Looked {
            id: &r.case.id,
            rows: &r.rows,
            duration_ms: r.duration_ms,
            why: &r.why,
            pytest: matches!(r.case.kind, TestKind::Pytest { .. }),
        })
        .collect();
    let roots: Vec<(&str, &str)> = ran.iter().filter_map(|r| cargo_root(&r.case)).collect();
    store(
        db,
        with_deep(
            cargo,
            ctx,
            &roots,
            feedback(&looked, "ran", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations),
        ),
    )
}

/// The feedback on tests that would run (a limit refusal, `--plan`), from their stored registrations.
pub(crate) fn planned_feedback(
    cargo: &Cargo,
    ctx: &Context,
    db: &dyn Store,
    to_run: &[(TestCase, Vec<String>)],
    per_package: &BTreeMap<String, usize>,
) -> Result<Vec<Feedback>, String> {
    let regs = db.all_registrations()?;
    let groups = db.all_groups()?;
    let expanded: std::collections::HashMap<String, Vec<cjin_rows::Row>> = to_run
        .iter()
        .filter_map(|(case, _)| {
            regs.by_test
                .get(&case.id)
                .and_then(|r| r.values().max_by_key(|rows| rows.len()))
                .map(|rows| (case.id.clone(), cjin_diff::expand_groups(rows, &groups)))
        })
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
    store(
        db,
        with_deep(
            cargo,
            ctx,
            &roots,
            feedback(&looked, "would run", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations),
        ),
    )
}

/// The code slop warnings first, then the other kinds.
fn with_deep(cargo: &Cargo, ctx: &Context, roots: &[(&str, &str)], rest: Vec<Feedback>) -> Vec<Feedback> {
    let mut metadata = BTreeMap::new();
    for (_, root) in roots {
        if !metadata.contains_key(*root) {
            if let Ok(meta) = cargo.workspace_meta(root) {
                metadata.insert(root.to_string(), meta);
            }
        }
    }
    let mut all = cjin_depth::deep_feedback(&ctx.repo.top, &metadata, roots, &ctx.config.feedback);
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

fn store(db: &dyn Store, found: Vec<Feedback>) -> Result<Vec<Feedback>, String> {
    for f in &found {
        db.save_feedback(&f.kind, &f.tests, &f.text())?;
    }
    Ok(found)
}

/// Resolve manifest folders once before counting sources.
fn packages(ctx: &Context, tests: &[Looked]) -> std::collections::BTreeSet<String> {
    tests
        .iter()
        .flat_map(|t| t.rows)
        .filter(|r| r.kind == cjin_rows::WT && r.name.ends_with(".rs"))
        .flat_map(|r| std::path::Path::new(&r.name).ancestors().skip(1))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|dir| ctx.repo.top.join(dir).join("Cargo.toml").is_file())
        .map(|d| d.to_string_lossy().into_owned())
        .collect()
}
