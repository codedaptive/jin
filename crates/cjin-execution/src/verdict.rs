use super::Stop;
use cjin_cases::{TestCase, TestKind};
use cjin_outcome::{cargo_outcome, pytest_outcome};
use cjin_runner::{run_reason, stopped_at_bound, Reason, TEST_DEADLINE};
use cjin_tracer::Traced;
use std::time::Duration;

pub(super) fn bound_message(id: &str, limit: Duration, told: bool, refused: bool) -> String {
    if refused {
        return cjin_runner::refused_by_stop(id);
    }
    if told { cjin_runner::told_to_stop(id) } else { stopped_at_bound(id, limit) }
}

pub(crate) fn verdict(
    case: &TestCase, run: &Traced, stopped: bool, stop: Option<Stop>, limit: Duration,
) -> (String, String, Option<Reason>) {
    if stop == Some(Stop::Bound) {
        return ("error".into(), bound_message(&case.id, limit, run.told, run.refused), Some(Reason::Unclear));
    }
    if stopped {
        let why = format!(
            "it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.",
            TEST_DEADLINE.as_secs()
        );
        return ("error".into(), why, Some(Reason::Limit));
    }
    let (outcome, why) = match (&case.kind, run.code) {
        (_, None) => return ("error".into(), run.why.clone(), Some(run_reason(false, None, run.signal, false))),
        (TestKind::Cargo { name, .. }, code) => cargo_outcome(code, &run.output, name),
        (_, code) => pytest_outcome(code, &run.output),
    };
    let reason = match outcome.as_str() {
        "pass" | "fail" | "skipped" => Reason::Reported,
        _ if said(&case.kind, &run.output) => Reason::Unclear,
        _ => run_reason(false, run.code, None, false),
    };
    (outcome, why, Some(reason))
}

fn said(kind: &TestKind, output: &str) -> bool {
    match kind {
        TestKind::Cargo { name, .. } => output.lines()
            .any(|line| line == format!("test {name} ... ok") || line == format!("test {name} ... FAILED")),
        _ => output.lines().any(|line| {
            line.contains(" in ") && line.starts_with(|c: char| c.is_ascii_digit() || c == '=')
                && (line.contains(" passed") || line.contains(" failed"))
        }),
    }
}

#[cfg(test)]
#[path = "verdict_tests.rs"]
mod tests;
