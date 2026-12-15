//! Gathering the feedback for one `prove`.

use crate::context::Context;
use cjin_cases::{TestCase, TestKind};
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
    imports: &ImportsByTest,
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
    store(
        db,
        with_deep(
            cargo,
            ctx,
            ran.iter().map(|r| &r.case),
            imports,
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
    let mut keys = Vec::new();
    let mut expanded = Vec::new();
    for (case, _) in to_run {
        let registrations = regs.by_test.get(&case.id);
        let rows = if matches!(case.kind, TestKind::Pytest { .. }) {
            regs.latest_key.get(&case.id).and_then(|key| {
                if !cjin_depth::is_program(&ctx.config.feedback, &case.file()) {
                    keys.push((case.id.as_str(), key.as_str()));
                }
                registrations?.get(key)
            })
        } else {
            registrations.and_then(|r| r.values().max_by_key(|rows| rows.len()))
        };
        expanded.push(rows.map(|r| cjin_diff::expand_groups(r, &groups)).unwrap_or_default());
    }
    let imports = if keys.is_empty() { ImportsByTest::new() } else { db.imports_for(&keys)? };
    let looked: Vec<Looked> = to_run
        .iter()
        .zip(&expanded)
        .map(|((case, why), rows)| {
            let duration_ms = *regs.duration_ms.get(&case.id).unwrap_or(&0);
            Looked { id: &case.id, rows, duration_ms, why, pytest: matches!(case.kind, TestKind::Pytest { .. }) }
        })
        .collect();
    store(
        db,
        with_deep(
            cargo,
            ctx,
            to_run.iter().map(|(case, _)| case),
            &imports,
            feedback(&looked, "would run", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations),
        ),
    )
}

/// The code slop warnings first, then the other kinds.
fn with_deep<'a>(
    cargo: &Cargo,
    ctx: &Context,
    cases: impl Iterator<Item = &'a TestCase> + Clone,
    imports: &ImportsByTest,
    rest: Vec<Feedback>,
) -> Vec<Feedback> {
    let roots: Vec<_> = cases.clone().filter_map(cargo_root).collect();
    let mut metadata = BTreeMap::new();
    for (_, root) in &roots {
        if !metadata.contains_key(*root) {
            if let Ok(meta) = cargo.workspace_meta(root) {
                metadata.insert(root.to_string(), meta);
            }
        }
    }
    let mut all = cjin_depth::deep_feedback(&ctx.repo.top, &metadata, &roots, &ctx.config.feedback);
    let python = cases.filter_map(|case| {
        let edges = imports.get(&case.id)?;
        Some((case.id.as_str(), case.file(), edges.as_slice()))
    });
    all.extend(cjin_depth::python::findings(python, &ctx.config.feedback));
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
    let messages: Vec<_> = found.iter().map(|f| Finding::Feedback {
        kind: &f.kind, tests: &f.tests, message: f.text(),
    }).collect();
    db.save_findings(&messages)?;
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
