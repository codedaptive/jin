use super::*;
use cjin_report::Ran;

impl Completed<'_> {
    pub(super) fn report(self, launch: &Launch, report: &mut Report, result_id: String, staged_run: Option<String>) {
        let Self { case, why, tests_left, mut run } = self;
        let kind = launch.kinds.get(&case.runner).map(String::as_str);
        let reads = run.rows.clone();
        let mut compiled = std::collections::BTreeSet::new();
        if let Some((_, _, members)) = run.group {
            compiled.extend(members.iter().map(|row| row.name.clone()));
            run.rows.extend(members);
        }
        report.ran.push(Ran {
            case: case.clone(),
            reason: cjin_store::reason_kept(kind, &run.outcome, &case.id, &run.output, run.reason.as_ref()).cloned(),
            outcome: cjin_store::saved_outcome(kind, &run.outcome, &case.id, &run.output).to_owned(),
            why_error: run.why, seconds: run.duration_ms.map(|ms| ms as f64 / 1000.0), result_id,
            output: if run.outcome == "pass" { String::new() } else { run.output },
            rows: run.rows, reads, compiled, why: why.to_vec(),
            duration_ms: run.duration_ms, file_duration_ms: run.file_duration_ms,
            started: run.started, started_monotonic: run.started_monotonic, ended_at: run.ended_at,
            ended_monotonic: run.ended_monotonic,
            evidence: run.evidence, tests_left, staged_run,
        });
    }
}

#[cfg(test)]
#[path = "completed_report_tests.rs"]
mod completed_report_tests;
