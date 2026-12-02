//! check_report_from_check: what `ccjin checks` says of one declared check, before anything has run.
use super::check_base::check_base;
use crate::report::{CheckReport, Verdict};
use checks::{Check, Cover};
use receipts::Verdict as R;

/// `c`'s id, kind and level, and what it would need to run. The programs it needs are checked in order: the
/// program `run` starts, unless it is a path (a script in the repository, not something to install), then each of
/// its tools. The first one `installed` says is missing makes the check "not available", naming it. Otherwise the
/// check is unproven, with its runner and what it covers as the reason: nothing ran, so it is never proven here.
pub(crate) fn check_report_from_check(c: &Check, installed: &dyn Fn(&str) -> bool) -> CheckReport {
    let base = check_base(c);
    let mut needed = c.run.first().filter(|p| !p.contains('/')).into_iter().chain(&c.tools);
    match needed.find(|p| !installed(p)) {
        Some(p) => CheckReport {
            verdict: Verdict::Receipt(R::NotAvailable),
            missing_tool: Some(p.clone()),
            reason: Some(format!("{p} is not installed")),
            ..base
        },
        None => CheckReport {
            verdict: Verdict::Unproven,
            reason: Some(format!(
                "runner {}; covers {}",
                c.runner.as_deref().unwrap_or("none"),
                cover_words(&c.cover)
            )),
            ..base
        },
    }
}

fn cover_words(c: &Cover) -> String {
    match c {
        Cover::Repository => "the whole repository".to_string(),
        Cover::Paths(paths) => paths.join(", "),
        Cover::Package(Some(p)) => format!("package {p}"),
        Cover::Package(None) => "its package".to_string(),
    }
}
