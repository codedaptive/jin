use super::*;
use crate::left_out_path::left_out_path;
use cjin_rows::registration_key;
use std::time::Instant;

pub(super) struct Completed<'a> {
    pub case: &'a TestCase,
    pub why: &'a [String],
    pub tests_left: Vec<String>,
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
}

fn left_out_reads(runs: &[Completed], launch: &Launch) -> Vec<(TestCase, String, Instant)> {
    if launch.left_out.is_empty() && launch.left_out_folders.is_empty() { return Vec::new(); }
    let mut first = None;
    let paths: Vec<_> = runs.iter().map(|done| {
        let members = done.run.group.iter().flat_map(|(_, _, members)| members);
        let path = left_out_path(launch, done.run.rows.iter().chain(members));
        if let Some(path) = path {
            first.get_or_insert_with(|| (path, Instant::now()));
        }
        path
    }).collect();
    let Some((first, met)) = first else { return Vec::new(); };
    runs.iter().zip(paths).map(|(done, path)| {
        (done.case.clone(), path.unwrap_or(first).clone(), met)
    }).collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record(
    launch: &Launch, db: &dyn Store, settlement: &dyn RunSettlement, platform: &str,
    report: &mut Report, mut runs: Vec<Completed>,
    read_left_out: &mut Vec<(TestCase, String, Instant)>, gate: WriteGate<'_>, versions: &Versions<'_>,
) -> Vec<StagedRun> {
    if runs.is_empty() { return Vec::new(); }
    let dropped = left_out_reads(&runs, launch);
    if !dropped.is_empty() {
        read_left_out.extend(dropped);
        return Vec::new();
    }
    let mut clean: Vec<_> = runs.iter_mut().filter(|done| done.run.untracked.is_empty()).collect();
    let (ids, staged_ids, staged) = publish(launch, db, settlement, platform, &mut clean, gate, versions);
    let mut positions = ids.into_iter().zip(staged_ids);
    save_findings(launch, db, report, &runs, gate);
    for done in runs {
        let (id, staged_run) = if done.run.untracked.is_empty() {
            positions.next().unwrap_or_default()
        } else {
            Default::default()
        };
        done.report(launch, report, id, staged_run);
    }
    staged
}

#[path = "completed_report.rs"]
mod completed_report;

#[path = "untracked_runs.rs"]
mod untracked_runs;

#[path = "error_finding.rs"]
mod error_finding;

fn publish(launch: &Launch, db: &dyn Store, settlement: &dyn RunSettlement, platform: &str,
    runs: &mut [&mut Completed], gate: WriteGate<'_>, versions: &Versions<'_>)
    -> (Vec<String>, Vec<Option<String>>, Vec<StagedRun>) {
    if runs.is_empty() { return Default::default(); }
    for done in runs.iter_mut() {
        let file = launch.file(done.case);
        let candidate = done.run.input_gap > 0 || launch.candidates.contains(&file);
        done.run.rows.push(cjin_rows::Row::isolation(&file, &launch.per_case, candidate));
    }
    if !gate.0.can_write(gate.1) { return Default::default(); }
    let keys: Vec<_> = runs.iter().map(|done| {
        let mut key = registration_key(&done.run.rows);
        if matches!(done.case.kind, cjin_cases::TestKind::Cargo { .. }) {
            key.insert_str(0, CARGO_EVIDENCE);
        }
        key
    }).collect();
    let saved = runs.iter().zip(&keys).map(|(done, key)| {
        let measured = launch.files.get(&done.case.id).map(String::as_str).zip(done.run.file_duration_ms);
        (done.case, done.saved(platform, key), measured, done.run.ended_at, done.run.ended_monotonic, &done.run.build_records)
    });
    save_made_with::save_made_with(db, settlement, launch.watch, saved, gate, versions)
}

fn save_findings(launch: &Launch, db: &dyn Store, report: &mut Report, runs: &[Completed], (latch, permit): WriteGate<'_>) {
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
        findings.extend(error_finding::error_finding(launch, case, run));
        findings.extend(leftover);
    }
    if !findings.is_empty() && latch.can_write(permit) {
        if let Err(error) = db.save_findings(&findings) {
            mark(latch, permit, "save_findings", error);
        }
    }
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod record_tests;
