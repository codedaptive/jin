use super::Stop;
use cjin_cases::{TestCase, TestKind};
use cjin_outcome::{cargo_clear_failed, cargo_finished, cargo_outcome, pytest_outcome};
use cjin_runner::{run_reason, stopped_at_bound, Reason};
use cjin_tracer::Traced;
use std::time::Duration;

pub(super) fn bound_message(id: &str, limit: Duration, told: bool, refused: bool) -> String {
    if refused { return cjin_runner::refused_by_stop(id); }
    if told { cjin_runner::told_to_stop(id) } else { stopped_at_bound(id, limit) }
}

pub(crate) fn verdict(
    case: &TestCase, run: &Traced, stopped: bool, stop: Option<Stop>, limit: Duration, alone: bool,
) -> (String, String, Option<Reason>) {
    if stop == Some(Stop::Bound) {
        return ("error".into(), bound_message(&case.id, limit, run.told, run.refused), Some(Reason::Unclear));
    }
    if stopped {
        if alone && reported_fail(&case.kind, &run.output) {
            return ("fail".into(), String::new(), Some(Reason::Reported));
        }
        return ("error".into(), cjin_runner::slow_test(None), Some(Reason::Limit));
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

fn reported_fail(kind: &TestKind, output: &str) -> bool {
    match kind {
        TestKind::Cargo { name, .. } => {
            let names = [name.as_str()];
            cargo_clear_failed(output, &names) == [true]
                && matches!(cargo_finished(output, &names).0.as_slice(), [Some((outcome, _))] if outcome == "fail")
        }
        _ => pytest_outcome(Some(1), output).0 == "fail",
    }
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
