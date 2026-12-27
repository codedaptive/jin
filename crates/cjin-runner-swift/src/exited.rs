use crate::{reported::reported, result::result, End, Ended};
use cjin_cases::TestCase;
use cjin_rows::Reason;
use cjin_runner::{run_reason, Ending, RunError, TestRun};
use std::process::ExitStatus;

pub(crate) fn exited(
    cases: &[&TestCase], ids: &[String], ended: &Ended, base: TestRun, output: String, status: ExitStatus,
    listed_now: impl FnOnce(&str) -> Result<bool, RunError>,
) -> Result<Vec<TestRun>, RunError> {
    if let Some(stray) = ended.keys().find(|id| !ids.contains(id)) {
        if let Some(kept) = reported(ids, ended, &base) {
            return Err(kept);
        }
        let message = format!(
            "{}: swift test also gave a result for {stray}, which was not asked for, so no result of the run is kept.", cases[0].id
        );
        return Err(RunError::from(Ending::Pending {
            reads: Vec::new(), message, fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None,
        }));
    }
    let found: Vec<Option<&End>> = ids.iter().map(|id| ended.get(id)).collect();
    if let Some(missing) = found.iter().position(Option::is_none) {
        return Err(reported(ids, ended, &base).unwrap_or_else(|| {
            let id = &cases[missing].id;
            if cases.len() > 1 {
                return RunError::unknown(id);
            }
            match listed_now(&ids[missing]) {
                Err(e) => e,
                Ok(false) => RunError::gone(id),
                Ok(true) => RunError::no_result(
                    id, run_reason(false, status.code(), cjin_runner::exit_signal(&status), false), &output,
                ),
            }
        }));
    }
    let failed = found.iter().flatten().any(|end| matches!(end.outcome.as_str(), "fail" | "error"));
    if !status.success() && !failed {
        if cases.len() > 1 {
            return Err(RunError::unknown(&cases[0].id));
        }
        let said = if found.iter().flatten().any(|end| end.outcome == "skipped") { "was skipped" } else { "passed" };
        let why = format!("swift test exited with {status} though the test {said}");
        return Ok(vec![TestRun { reason: Some(Reason::Unclear), why, output, ..base }]);
    }
    let own: f64 = found.iter().flatten().map(|end| end.seconds).sum();
    let overhead = (base.duration_ms - (own * 1000.0) as i64).max(0) / cases.len() as i64;
    Ok(found.into_iter().flatten().map(|end| result(end, &base, overhead)).collect())
}
