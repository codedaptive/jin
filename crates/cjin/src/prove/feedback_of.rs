//! Gathering the feedback for one `prove`.

use crate::context::Context;
use cjin_cases::{TestCase, TestKind};
use cjin_feedback::{feedback, Looked};
use cjin_report::{Feedback, Ran};
use cjin_store::*;

use std::collections::BTreeMap;

/// The feedback on the tests that ran, each kind stored once as a finding.
pub(crate) fn ran_feedback(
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
    store(db, feedback(&looked, "ran", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations))
}

/// The feedback on tests that would run (a limit refusal, `--plan`), from their stored registrations.
pub(crate) fn planned_feedback(
    ctx: &Context,
    db: &dyn Store,
    to_run: &[(TestCase, Vec<String>)],
    per_package: &BTreeMap<String, usize>,
) -> Result<Vec<Feedback>, String> {
    let regs = db.all_registrations()?;
    let groups = db.all_groups()?;
    let mut expanded = Vec::new();
    for (case, _) in to_run {
        let registrations = regs.by_test.get(&case.id);
        let rows = if matches!(case.kind, TestKind::Pytest { .. }) {
            regs.latest_key.get(&case.id).and_then(|key| registrations?.get(key))
        } else {
            registrations.and_then(|r| r.values().max_by_key(|rows| rows.len()))
        };
        expanded.push(rows.map(|r| cjin_diff::expand_groups(r, &groups)).unwrap_or_default());
    }
    let looked: Vec<Looked> = to_run
        .iter()
        .zip(&expanded)
        .map(|((case, why), rows)| {
            let duration_ms = *regs.duration_ms.get(&case.id).unwrap_or(&0);
            Looked { id: &case.id, rows, duration_ms, why, pytest: matches!(case.kind, TestKind::Pytest { .. }) }
        })
        .collect();
    store(db, feedback(&looked, "would run", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations))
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
