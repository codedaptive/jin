//! full_receipt_from_run: one run of a check turned into its full receipt, before it is scrubbed and sealed.
use std::path::Path;

use checks::{kind_word, Check, CheckFile, Cover};
use receipts::{
    check_cover_rules, check_definition_hash_with, file_digests, scrub_test_name, test_list_hash, CheckPart,
    CodePart, CoverEntry, DurationWord, Durations, FailingTest, FullReceipt, Receipt, TestsPart, TimeAnswer, TimePart,
};
use runners::{build_time_from_log, CheckRun, CoveredCode, TestEntry, TestOutcome};

use super::skipped_names::skipped_names;
use super::{definition_json, RunInputs};
use crate::proof::cover_refs_with;

/// The full receipt of `run` (spec s7), with no id and nothing scrubbed, and no `reproduces` part: a reproduce sets
/// that after comparing. `check` holds the check's id, kind word, level, and `definition_json` and
/// `check_definition_hash_with`, both over `files`, the check files it was read from. `code` holds the run's hash
/// before it (else `covered.hash`) and after it (else the hash before), the cover word (`whole`, `declared` or
/// `package`), the declared paths of a `Cover::Paths` check (else none), and the digest of each file `cover_refs_with`
/// names in `covered` (`receipts::file_digests` with the check's cover rules), with `package`, a package cover's paths
/// worked out before the run, covered in place of the check's cover; it reads no manifest.
/// `tests` counts the entries by outcome, lists each failing one with its place and message (`""` where the output
/// gave none), names the list by `receipts::test_list_hash` of the scrubbed names, and carries the run's missing
/// tests. `flaky` lists the flaky entries in order, the same way; they count as passed. The outcome is the run's. The
/// receipt also names the skipped tests (`skipped_names`), `inputs.replaces`, `inputs.settles` and the numbers a
/// measure printed (`inputs.numbers`).
/// `durations` says the wall time is measured when the run has a report and the CPU time when the report has one, each
/// else not observed, and the build time is measured when the check's runner reads one from the log in the file at
/// `inputs.log` (`runners::build_time_from_log`, line by line), else not observed; `time` keeps the measured seconds,
/// and a time not measured has no number (a wall or CPU field holds the 0.0 sealing writes, `build_seconds` is
/// `None`). `log` keeps its default: `run_output_from` sets it from the log's bytes.
// The rest keeps this FullReceipt literal building when FullReceipt gains a field.
#[allow(clippy::needless_update)]
pub fn full_receipt_from_run(
    check: &Check,
    files: &[CheckFile],
    covered: &CoveredCode,
    package: Option<&[String]>,
    run: &CheckRun,
    inputs: &RunInputs,
) -> FullReceipt {
    let cover: Vec<CoverEntry> = cover_refs_with(check, package, &covered.entries).into_iter().cloned().collect();
    let names: Vec<String> = run.entries.iter().map(|entry| scrub_test_name(&entry.name)).collect();
    let (time, durations) = times(check, run, inputs.started_ms, &inputs.log);
    // `reach`, `build`, `signature` and `log` are not set here and keep their default; the base also keeps this literal
    // building when receipts adds a field.
    #[allow(clippy::needless_update)]
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: check.id.clone(),
            kind: kind_word(check.kind).to_string(),
            level: check.level.clone(),
            definition: definition_json(check, files),
            definition_hash: check_definition_hash_with(check, files),
        },
        code: CodePart {
            files: file_digests(&cover, &check_cover_rules(check)),
            ..code_part(check, covered, run, inputs)
        },
        platform: inputs.platform.clone(),
        tools: inputs.tools.clone(),
        machine: inputs.machine.clone(),
        outcome: run.outcome.clone(),
        tests: tests_part(&run.entries, &names, inputs.earlier_list.clone(), run.missing.clone()),
        flaky: run.entries.iter().filter(|entry| entry.flaky).map(failing_test).collect(),
        selection: "all".to_string(),
        time,
        durations: Some(durations),
        ..Default::default()
    };
    FullReceipt {
        receipt,
        numbers: inputs.numbers.clone(),
        reproduces: None,
        replaces: inputs.replaces.clone(),
        settles: inputs.settles.clone(),
        skipped_tests: skipped_names(&run.entries),
        ..Default::default()
    }
}

// The rest keeps this CodePart literal building when CodePart gains a field.
#[allow(clippy::needless_update)]
fn code_part(check: &Check, covered: &CoveredCode, run: &CheckRun, inputs: &RunInputs) -> CodePart {
    let before = run.code_before.clone().unwrap_or_else(|| covered.hash.clone());
    let (cover, paths) = match &check.cover {
        Cover::Repository => ("whole", Vec::new()),
        Cover::Paths(paths) => ("declared", paths.clone()),
        Cover::Package(_) => ("package", Vec::new()),
    };
    CodePart {
        after: run.code_after.clone().unwrap_or_else(|| before.clone()),
        before,
        cover: cover.to_string(),
        paths,
        commit: inputs.commit.clone(),
        clean: inputs.clean,
        sealed: inputs.sealed,
        ..Default::default()
    }
}

fn tests_part(entries: &[TestEntry], names: &[String], earlier_list: Option<String>, missing: Vec<String>) -> TestsPart {
    let count = |outcome: TestOutcome| {
        u64::try_from(entries.iter().filter(|entry| entry.outcome == outcome).count()).unwrap_or(u64::MAX)
    };
    TestsPart {
        passed: count(TestOutcome::Passed),
        failed: count(TestOutcome::Failed),
        skipped: count(TestOutcome::Skipped),
        failures: entries
            .iter()
            .filter(|entry| entry.outcome == TestOutcome::Failed)
            .map(failing_test)
            .collect(),
        list: test_list_hash(names),
        earlier_list,
        missing,
    }
}

/// `entry` as a receipt's failing test, `""` where it has no place or message.
fn failing_test(entry: &TestEntry) -> FailingTest {
    FailingTest {
        name: entry.name.clone(),
        place: entry.place.clone().unwrap_or_default(),
        message: entry.message.clone().unwrap_or_default(),
    }
}

/// The run's times and their words: the wall and CPU times from one reading of its report, the build time from what
/// the check's runner reads in the log file at `log` (`runners::build_time_from_log`), measured only when it reads one.
fn times(check: &Check, run: &CheckRun, started_ms: u64, log: &Path) -> (TimePart, Durations) {
    // A time not measured holds 0.0 only as the placeholder sealing writes: its word says it was not measured, and
    // the sealed text writes it as null.
    let (wall, wall_seconds, cpu, cpu_seconds) = match &run.report {
        None => (DurationWord::NotObserved, 0.0, DurationWord::NotObserved, 0.0),
        Some(report) => match report.cpu {
            None => (DurationWord::Measured, report.wall.as_secs_f64(), DurationWord::NotObserved, 0.0),
            Some(cpu) => (DurationWord::Measured, report.wall.as_secs_f64(), DurationWord::Measured, cpu.as_secs_f64()),
        },
    };
    let (build, build_seconds) = match build_time_from_log(check, log) {
        TimeAnswer::Measured(seconds) => (DurationWord::Measured, Some(seconds)),
        _ => (DurationWord::NotObserved, None),
    };
    let time = TimePart { started_ms, wall_seconds, cpu_seconds, build_seconds, load: None };
    (time, Durations { wall, cpu, build })
}
