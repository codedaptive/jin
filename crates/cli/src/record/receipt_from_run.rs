//! receipt_from_run: one run of a check turned into its sealed, scrubbed receipt and the output publishing takes.
use checks::{kind_word, Check, CheckFile, Cover};
use receipts::{
    check_cover_rules, check_definition_hash_with, file_digests, scrub_full_receipt, scrub_test_name,
    seal_full_receipt, sha256_hex, test_list_hash, CheckPart, CodePart, FailingTest, FullReceipt, LogPart, Receipt,
    RunOutput, TestsPart, TimePart,
};
use runners::{CheckRun, CoveredCode, TestEntry, TestOutcome};
use serde_json::{json, Value};

use super::skipped_names::skipped_names;
use super::{definition_json, RunInputs};
use crate::proof::cover_of;

/// The receipt of `run` (spec s7), scrubbed with `inputs.scrub` and then sealed, in the `RunOutput` the store
/// publishes. `check` holds the check's id, kind word, level, `definition_json` and `check_definition_hash_with`
/// over `files`, the check files it was read from. `code` holds the run's hash before it (else `covered.hash`) and
/// after it (else the hash before), the cover word (`whole`, `declared` or `package`), the declared paths of a
/// `Cover::Paths` check (else none), and the digest of each file `cover_of` names (`receipts::file_digests` with the
/// check's cover rules). `tests` counts the entries by outcome, lists each failing one with its place and message
/// (`""` where the output gave none), names the list by `receipts::test_list_hash` of the scrubbed names, and carries
/// the run's missing tests; the receipt also names the skipped tests (`skipped_names`), the receipts
/// `inputs.replaces` names and the numbers a measure printed (`inputs.numbers`), each left out of its text when
/// empty. `time` takes the wall and CPU seconds from the run's report (0 when there is none), and `log` the log's
/// length in characters (of its bytes read as UTF-8, a bad sequence counting as one) and its SHA-256.
/// The output's results are one object per entry: `name`, `outcome` (`passed`, `failed` or `skipped`), `place` and
/// `message` (`null` where absent).
/// When `cover_of` cannot read the cover (a package it cannot resolve), its error is returned and no receipt is made.
pub fn receipt_from_run(
    check: &Check,
    files: &[CheckFile],
    covered: &CoveredCode,
    run: &CheckRun,
    inputs: RunInputs,
) -> Result<RunOutput, String> {
    let names: Vec<String> = run.entries.iter().map(|entry| scrub_test_name(&entry.name)).collect();
    let receipt = Receipt {
        id: String::new(),
        check: CheckPart {
            id: check.id.clone(),
            kind: kind_word(check.kind).to_string(),
            level: check.level.clone(),
            definition: definition_json(check),
            definition_hash: check_definition_hash_with(check, files),
        },
        code: code_part(check, covered, run, &inputs)?,
        platform: inputs.platform.clone(),
        tools: inputs.tools.clone(),
        machine: inputs.machine.clone(),
        outcome: run.outcome.clone(),
        tests: tests_part(&run.entries, &names, inputs.earlier_list.clone(), run.missing.clone()),
        selection: "all".to_string(),
        time: time_part(run, inputs.started_ms),
        log: LogPart {
            chars: u64::try_from(String::from_utf8_lossy(&inputs.log).chars().count()).unwrap_or(u64::MAX),
            hash: sha256_hex(&inputs.log),
        },
    };
    let full = FullReceipt {
        receipt,
        numbers: inputs.numbers,
        reproduces: None,
        replaces: inputs.replaces,
        skipped_tests: skipped_names(&run.entries),
    };
    Ok(RunOutput {
        // The seal refuses a number that is not finite; runners gives a measure's numbers finite only, and this
        // receipt holds no claim or tolerance.
        sealed: seal_full_receipt(scrub_full_receipt(full, &inputs.scrub)).map_err(|error| error.to_string())?,
        test_names: names,
        scope: inputs.scope,
        results: Value::Array(run.entries.iter().map(result_json).collect()),
        log: inputs.log,
    })
}

fn code_part(check: &Check, covered: &CoveredCode, run: &CheckRun, inputs: &RunInputs) -> Result<CodePart, String> {
    let before = run.code_before.clone().unwrap_or_else(|| covered.hash.clone());
    let (cover, paths) = match &check.cover {
        Cover::Repository => ("whole", Vec::new()),
        Cover::Paths(paths) => ("declared", paths.clone()),
        Cover::Package(_) => ("package", Vec::new()),
    };
    Ok(CodePart {
        after: run.code_after.clone().unwrap_or_else(|| before.clone()),
        before,
        cover: cover.to_string(),
        paths,
        files: file_digests(&cover_of(check, &covered.entries)?, &check_cover_rules(check)),
        commit: inputs.commit.clone(),
        clean: inputs.clean,
        sealed: inputs.sealed,
    })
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
            .map(|entry| FailingTest {
                name: entry.name.clone(),
                place: entry.place.clone().unwrap_or_default(),
                message: entry.message.clone().unwrap_or_default(),
            })
            .collect(),
        list: test_list_hash(names),
        earlier_list,
        missing,
    }
}

fn time_part(run: &CheckRun, started_ms: u64) -> TimePart {
    let report = run.report.as_ref();
    TimePart {
        started_ms,
        wall_seconds: report.map_or(0.0, |report| report.wall.as_secs_f64()),
        cpu_seconds: report.and_then(|report| report.cpu).map_or(0.0, |cpu| cpu.as_secs_f64()),
        build_seconds: None,
        load: None,
    }
}

fn result_json(entry: &TestEntry) -> Value {
    let outcome = match entry.outcome {
        TestOutcome::Passed => "passed",
        TestOutcome::Failed => "failed",
        TestOutcome::Skipped => "skipped",
    };
    json!({ "name": entry.name, "outcome": outcome, "place": entry.place, "message": entry.message })
}
