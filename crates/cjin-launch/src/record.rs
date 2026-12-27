use super::*;
use cjin_report::Ran;
use crate::left_out_path::left_out_path;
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
            reason: run.reason.clone(),
            output: &run.output,
            caller: "cjin",
            group: run.group.as_ref().map(|(n, h, m)| (n.as_str(), h.as_str(), m.as_slice())),
        }
    }

    fn report(self, report: &mut Report, result_id: String) {
        let Self { case, why, mut run } = self;
        let reads = run.rows.clone();
        let mut compiled = std::collections::BTreeSet::new();
        if let Some((_, _, members)) = run.group {
            compiled.extend(members.iter().map(|row| row.name.clone()));
            run.rows.extend(members);
        }
        report.ran.push(Ran {
            case: case.clone(),
            reason: cjin_store::reason_kept(&run.outcome, &case.id, &run.output, run.reason.as_ref()).cloned(),
            outcome: cjin_store::saved_outcome(&run.outcome, &case.id, &run.output).to_owned(),
            why_error: run.why, seconds: run.duration_ms as f64 / 1000.0, result_id,
            output: if run.outcome == "pass" { String::new() } else { run.output },
            rows: run.rows, reads, compiled, why: why.to_vec(), duration_ms: run.duration_ms,
        });
    }
}

fn left_out_reads(runs: &[Completed], launch: &Launch) -> Vec<(TestCase, String)> {
    if launch.left_out.is_empty() && launch.left_out_folders.is_empty() { return Vec::new(); }
    let paths: Vec<_> = runs.iter().map(|done| {
        let members = done.run.group.iter().flat_map(|(_, _, members)| members);
        left_out_path(launch, done.run.rows.iter().chain(members))
    }).collect();
    let Some(&first) = paths.iter().flatten().next() else { return Vec::new(); };
    runs.iter().zip(paths).map(|(done, path)| {
        (done.case.clone(), path.unwrap_or(first).clone())
    }).collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record(
    launch: &Launch, db: &dyn Store, platform: &str, report: &mut Report, runs: Vec<Completed>,
    read_left_out: &mut Vec<(TestCase, String)>, latch: &Latch, versions: &Versions<'_>,
) {
    let (skipped, results): (Vec<_>, _) = runs.into_iter().partition(|done| done.run.outcome == "skipped");
    record_results(launch, db, platform, report, results, read_left_out, latch, versions);
    for done in skipped {
        done.report(report, String::new());
    }
}

#[allow(clippy::too_many_arguments)]
fn record_results(
    launch: &Launch, db: &dyn Store, platform: &str, report: &mut Report, mut runs: Vec<Completed>,
    read_left_out: &mut Vec<(TestCase, String)>, latch: &Latch, versions: &Versions<'_>,
) {
    if runs.is_empty() { return; }
    let dropped = left_out_reads(&runs, launch);
    if !dropped.is_empty() {
        read_left_out.extend(dropped);
        return;
    }
    let mut clean: Vec<_> = runs.iter_mut().filter(|done| done.run.untracked.is_empty()).collect();
    let mut ids = publish(launch, db, platform, &mut clean, latch, versions).into_iter();
    save_findings(launch, db, report, &runs, latch);
    for done in runs {
        let id = if done.run.untracked.is_empty() {
            ids.next().unwrap_or_default()
        } else {
            String::new()
        };
        done.report(report, id);
    }
}

#[path = "untracked_runs.rs"]
mod untracked_runs;

fn publish(launch: &Launch, db: &dyn Store, platform: &str, runs: &mut [&mut Completed],
    latch: &Latch, versions: &Versions<'_>) -> Vec<String> {
    if runs.is_empty() { return Vec::new(); }
    for done in runs.iter_mut() {
        let file = launch.file(done.case);
        let candidate = done.run.input_gap > 0 || launch.candidates.contains(&file);
        done.run.rows.push(cjin_rows::Row::isolation(&file, &launch.per_case, candidate));
    }
    if !latch.can_write() { return Vec::new(); }
    let keys: Vec<_> = runs.iter().map(|done| {
        let mut key = registration_key(&done.run.rows);
        if matches!(done.case.kind, cjin_cases::TestKind::Cargo { .. }) {
            key.insert_str(0, CARGO_EVIDENCE);
        }
        key
    }).collect();
    let saved = runs.iter().zip(&keys).map(|(done, key)| (done.case, done.saved(platform, key)));
    save_made_with::save_made_with(db, saved, latch, versions)
}

fn save_findings(launch: &Launch, db: &dyn Store, report: &mut Report, runs: &[Completed], latch: &Latch) {
    let mut findings = Vec::new();
    let mut candidates = std::collections::BTreeSet::new();
    for done @ Completed { case, run, .. } in runs {
        untracked_runs::untracked_runs(report, done);
        let leftover = (!run.leftovers.is_empty()).then(|| {
            let message = format!("{} left behind {}. Remove test outputs before returning.", case.id, run.leftovers.join(", "));
            report.findings.push(message.clone());
            Finding::Feedback { kind: "leftover", tests: std::slice::from_ref(&case.id), message }
        });
        if !run.untracked.is_empty() { continue; }
        if run.input_gap > 0 && candidates.insert(launch.file(case)) {
            let file = launch.file(case);
            let message = format!("{file} is a per-case candidate. At least one case used {} fewer inputs than the file union. To require this on every machine, set [feedback] per_case = [{file:?}].", run.input_gap);
            findings.push(Finding::Feedback { kind: "per_case", tests: std::slice::from_ref(&case.id), message });
        }
        if run.outcome == "error" {
            findings.push(Finding::Event {
                kind: "error", test: &case.id, files: vec![case.file()], message: format!("{}: {}", case.id, run.why),
            });
        }
        findings.extend(leftover);
    }
    if !findings.is_empty() && latch.can_write() {
        if let Err(error) = db.save_findings(&findings) {
            mark(latch, "save_findings", error);
        }
    }
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod record_tests;
