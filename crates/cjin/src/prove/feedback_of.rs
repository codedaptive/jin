use crate::context::Context;
use cjin_cases::TestKind;
use cjin_feedback::{feedback, tests_per_package, Looked};
use cjin_report::{Feedback, Ran, Report};
use std::collections::BTreeMap;

pub(super) fn feedback_of(ctx: &Context, report: &Report) -> Vec<Feedback> {
    let tests: Vec<_> = report.answered.iter().map(|(case, _)| case)
        .chain(report.ran.iter().map(|r| &r.case))
        .cloned()
        .collect();
    ran_feedback(ctx, &report.ran, &tests_per_package(&tests))
}

fn ran_feedback(ctx: &Context, ran: &[Ran], per_package: &BTreeMap<String, usize>) -> Vec<Feedback> {
    let looked: Vec<Looked> = ran
        .iter()
        .map(|r| Looked {
            id: &r.case.id,
            package: match &r.case.kind {
                TestKind::Cargo { root, .. } => Some(root.as_str()),
                _ => None,
            },
            rows: &r.rows,
            duration_ms: r.duration_ms,
            why: &r.why,
            pytest: matches!(r.case.kind, TestKind::Pytest { .. }),
        })
        .collect();
    feedback(&looked, "ran", per_package, &packages(ctx, &looked), ctx.config.feedback.recommendations)
}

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
