//! Publish completed runs together, keeping result ids aligned with their tests.
use super::*;
use cjin_report::Ran;
use cjin_rows::registration_key;

pub(super) struct Completed<'a> {
    pub case: &'a TestCase,
    pub why: &'a [String],
    pub run: TestRun,
}

impl Completed<'_> {
    fn saved<'a>(&'a self, platform: &'a str, key: &'a str) -> SavedRun<'a> {
        let run = &self.run;
        SavedRun {
            test: &self.case.id,
            key,
            rows: &run.rows,
            duration_ms: run.duration_ms,
            platform,
            outcome: &run.outcome,
            output: &run.output,
            caller: "cjin",
            group: run.group.as_ref().map(|(n, h, m)| (n.as_str(), h.as_str(), m.as_slice())),
        }
    }

    /// Only committed results enter the report. Move the rows instead of copying every path.
    fn report(self, report: &mut Report, result_id: String) {
        let Self { case, why, mut run } = self;
        if run.outcome == "pass" {
            run.output = String::new();
        }
        let reads = run.rows.clone();
        let mut compiled = std::collections::BTreeSet::new();
        if let Some((_, _, members)) = run.group {
            compiled.extend(members.iter().map(|row| row.name.clone()));
            run.rows.extend(members);
        }
        report.ran.push(Ran {
            case: case.clone(), outcome: run.outcome, why_error: run.why,
            seconds: run.duration_ms as f64 / 1000.0, result_id, output: run.output,
            rows: run.rows, reads, compiled, why: why.to_vec(), duration_ms: run.duration_ms,
        });
    }
}

/// Try one atomic write. If it rolls back, keep the prefix before the first rejected
/// result. Each retry halves the remaining range and never repeats a committed write.
fn publish(db: &dyn Observations, saved: &[SavedRun]) -> (Vec<String>, Result<(), String>) {
    let error = match db.save_runs(saved) {
        Ok(ids) => return (ids, Ok(())),
        Err(error) => error,
    };
    let mut ids = Vec::new();
    let mut rejected = saved.len();
    while rejected > ids.len() + 1 {
        let end = (ids.len() + rejected) / 2;
        match db.save_runs(&saved[ids.len()..end]) {
            Ok(prefix) => ids.extend(prefix),
            Err(_) => rejected = end,
        }
    }
    (ids, Err(error))
}

/// Saves one file run's completed tests together, keeping a saved prefix when a later one is refused. A passing
/// run's output is not kept in the report once saved: the report prints only the output of a run that did not pass.
pub(super) fn record(
    launch: &Launch, db: &dyn Store, platform: &str, report: &mut Report, mut runs: Vec<Completed>,
) -> Result<(), String> {
    if runs.is_empty() { return Ok(()); }
    for done in &mut runs {
        let file = launch.file(done.case);
        let candidate = done.run.input_gap > 0 || launch.candidates.contains(&file);
        done.run.rows.push(cjin_rows::Row::isolation(&file, &launch.per_case, candidate));
    }
    let keys: Vec<_> = runs.iter().map(|done| {
        let mut key = registration_key(&done.run.rows);
        if matches!(done.case.kind, cjin_cases::TestKind::Cargo { .. }) {
            key.insert_str(0, CARGO_EVIDENCE);
        }
        key
    }).collect();
    let saved: Vec<_> = runs.iter().zip(&keys).map(|(done, key)| done.saved(platform, key)).collect();
    let (ids, publication) = publish(db, &saved);
    report.pending.extend(runs.drain(ids.len()..).map(|done| (done.case.clone(), done.why.to_vec())));
    let mut findings = Vec::new();
    let mut candidates = std::collections::BTreeSet::new();
    for Completed { case, run, .. } in &runs {
        if run.input_gap > 0 && candidates.insert(launch.file(case)) {
            let file = launch.file(case);
            let message = format!("{file} is a per-case candidate. At least one case used {} fewer inputs than the file union. Jin will retry cases separately on the next change. To require this on every machine, set [feedback] per_case = [{file:?}].", run.input_gap);
            findings.push(Finding::Feedback { kind: "per_case", tests: std::slice::from_ref(&case.id), message });
        }
        if run.outcome == "error" {
            findings.push(Finding::Event {
                kind: "error", test: &case.id, files: vec![case.file()], message: format!("{}: {}", case.id, run.why),
            });
        }
        if !run.leftovers.is_empty() {
            let finding = format!("{} left behind {}. Remove test outputs before returning.", case.id, run.leftovers.join(", "));
            findings.push(Finding::Feedback {
                kind: "leftover", tests: std::slice::from_ref(&case.id), message: finding.clone(),
            });
            report.findings.push(finding);
        }
    }
    let result = db.save_findings(&findings);
    for (done, id) in runs.into_iter().zip(ids) {
        done.report(report, id);
    }
    publication.and(result)
}
