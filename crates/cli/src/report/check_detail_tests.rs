use super::check_detail::check_detail;
use super::{CheckReport, TestCounts, Verdict};
use receipts::{DurationWord, Verdict as R};

fn counts(passed: u64, failed: u64, skipped: u64) -> Option<TestCounts> {
    Some(TestCounts { passed, failed, skipped })
}

#[test]
fn check_detail_shows_failed_run_reasons() {
    let ran = CheckReport {
        verdict: Verdict::Receipt(R::Failed),
        ran_seconds: Some(3),
        changed_since: Some(super::OtherReceipt { platform: "linux-x86_64".into(), verdict: R::Proven, receipt: "abc".into() }),
        ..CheckReport::default()
    };
    let rows = [
        (
            "changed files named",
            CheckReport { changed: vec!["src/a.txt".into()], settles: vec!["def".into()], ..ran.clone() },
            "ran 3 s  src/a.txt changed since receipt abc (proven)  once disputed",
        ),
        (
            "broken run with changed files",
            CheckReport {
                verdict: Verdict::Receipt(R::Broken),
                reason: Some("boom".into()),
                changed: vec!["src/a.txt".into()],
                ..ran.clone()
            },
            "boom  src/a.txt changed since receipt abc (proven)",
        ),
        (
            "changed files not known",
            CheckReport { changed_not_known: true, ..ran },
            "ran 3 s  the covered code changed since receipt abc (proven); which files is not known here",
        ),
        ("ran", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), ran_seconds: Some(3), ..CheckReport::default() }, "the build failed: error: x  ran 3 s"),
        ("counts", CheckReport { verdict: Verdict::Receipt(R::Failed), tests: counts(0, 1, 0), reason: Some("the build failed: error: x".into()), ran_seconds: Some(1), ..CheckReport::default() }, "1 test, 1 failed  the build failed: error: x  ran 1 s"),
        ("newline", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: a\nb".into()), ran_seconds: Some(3), ..CheckReport::default() }, "the build failed: a; b  ran 3 s"),
        ("wall not observed", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), ran_duration: Some(DurationWord::NotObserved), ..CheckReport::default() }, "the build failed: error: x  ran, wall time not observed"),
        ("answered", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), receipt: Some("8b21d04c7e11a3f2".into()), answered: true, ..CheckReport::default() }, "the build failed: error: x  receipt 8b21d04c7e11a3f2; nothing it covers has changed; not run again"),
        ("decided, ran here", CheckReport { verdict: Verdict::Receipt(R::Failed), tests: counts(0, 1, 0), receipt: Some("636a8682cbf9a0a6".into()), platform: Some("linux-x86_64".into()), answered: true, ran_seconds: Some(3), ran_duration: Some(DurationWord::Measured), ..CheckReport::default() }, "1 test, 1 failed  receipt 636a8682cbf9a0a6, linux-x86_64 decides; ran here 3 s"),
        ("decided, wall not observed", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), receipt: Some("636a8682cbf9a0a6".into()), platform: Some("linux-x86_64".into()), answered: true, ran_duration: Some(DurationWord::NotObserved), ..CheckReport::default() }, "the build failed: error: x  receipt 636a8682cbf9a0a6, linux-x86_64 decides; ran here, wall time not observed"),
    ];
    let mut failures = Vec::new();
    for (name, check, expected) in rows {
        let got = check_detail(&check, "run");
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn run_answered_from_a_receipt() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        tests: counts(214, 0, 0),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        platform: Some("macos-arm64".to_string()),
        answered: true,
        ..CheckReport::default()
    };
    assert_eq!(
        check_detail(&c, "run"),
        "214 tests  receipt 3fa9c2e1b07d55a0, macos-arm64; nothing it covers has changed; not run again"
    );
}

#[test]
fn run_answered_with_no_counts_and_no_platform() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::Failed),
        receipt: Some("8b21d04c7e11a3f2".to_string()),
        answered: true,
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "run"), "receipt 8b21d04c7e11a3f2; nothing it covers has changed; not run again");
}

#[test]
fn run_that_ran_counts_skipped_tests_too() {
    let c = CheckReport { verdict: Verdict::Receipt(R::Proven), tests: counts(3, 0, 2), ran_seconds: Some(7), ..CheckReport::default() };
    assert_eq!(check_detail(&c, "run"), "5 tests  ran 7 s");
}

#[test]
fn one_test_is_singular_and_one_failed_is_named() {
    let c = CheckReport { verdict: Verdict::Receipt(R::Failed), tests: counts(0, 1, 0), ran_seconds: Some(1), ..CheckReport::default() };
    assert_eq!(check_detail(&c, "run"), "1 test, 1 failed  ran 1 s");
}

#[test]
fn run_that_ran_without_counts() {
    let c = CheckReport { verdict: Verdict::Receipt(R::Proven), ran_seconds: Some(12), ..CheckReport::default() };
    for (verb, check, expected) in [
        ("run", c, "ran 12 s"),
        ("learn", CheckReport { verdict: Verdict::Receipt(R::Proven), ran_seconds: Some(3), ..CheckReport::default() }, "ran 3 s"),
    ] {
        assert_eq!(check_detail(&check, verb), expected, "{verb}");
    }
}

#[test]
fn proven_on_this_code_with_level_or_platform_or_neither() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        platform: Some("linux-x86_64".to_string()),
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "proven"), "on this code  receipt 3fa9c2e1b07d55a0  (linux-x86_64)");
    let bare = CheckReport { platform: None, ..c.clone() };
    assert_eq!(check_detail(&bare, "status"), "on this code  receipt 3fa9c2e1b07d55a0");
    let level = CheckReport { level: Some("unit".to_string()), ..c };
    assert_eq!(check_detail(&level, "status"), "on this code  receipt 3fa9c2e1b07d55a0  (unit; linux-x86_64)");
}

#[test]
fn s5_status_line_ends_with_what_the_receipt_covers() {
    let c = CheckReport {
        level: Some("unit".to_string()),
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        platform: Some("macos-arm64".to_string()),
        covers: vec!["store/".to_string(), "Cargo.lock".to_string()],
        ..CheckReport::default()
    };
    assert_eq!(
        check_detail(&c, "status"),
        "on this code  receipt 3fa9c2e1b07d55a0  (unit; macos-arm64; covers store/, Cargo.lock)"
    );
}

#[test]
fn covers_alone_still_gets_its_parentheses_on_a_failed_proven() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::Failed),
        receipt: Some("8b21d04c7e11a3f2".to_string()),
        covers: vec!["search/".to_string()],
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "proven"), "on this code  receipt 8b21d04c7e11a3f2  (covers search/)");
}

#[test]
fn unproven_reports_known_and_unknown_changed_files() {
    let unknown = CheckReport {
        receipt: Some("abc".into()),
        changed_not_known: true,
        receipt_verdict: Some(Verdict::Receipt(R::Failed)),
        ..CheckReport::default()
    };
    let c = CheckReport {
        receipt: Some("8b21d04c7e11a3f2".to_string()),
        changed: vec!["a.rs".to_string(), "b.rs".to_string()],
        receipt_verdict: Some(Verdict::Receipt(R::Proven)),
        ..CheckReport::default()
    };
    for (report, expected) in [
        (c, "a.rs, b.rs changed since receipt 8b21d04c7e11a3f2 (proven)"),
        (unknown, "the covered code changed since receipt abc (failed); which files is not known here; ccjin run runs the check again"),
    ] {
        assert_eq!(check_detail(&report, "status"), expected);
    }
}

#[test]
fn unproven_without_changes_gives_its_reason_or_no_receipt() {
    let c = CheckReport { reason: Some("the check's definition changed".to_string()), ..CheckReport::default() };
    assert_eq!(check_detail(&c, "status"), "the check's definition changed");
    assert_eq!(check_detail(&CheckReport::default(), "status"), "no receipt for this code");
}

#[test]
fn not_available_without_a_reason_names_the_tool() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::NotAvailable),
        missing_tool: Some("docker".to_string()),
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "run"), "docker is not installed");
}

#[test]
fn hung_broken_and_no_tests_give_their_reason() {
    for v in [Verdict::Receipt(R::Hung), Verdict::Receipt(R::Broken), Verdict::Receipt(R::NoTests)] {
        let c = CheckReport { verdict: v, reason: Some("killed after 600 s".to_string()), ..CheckReport::default() };
        assert_eq!(check_detail(&c, "run"), "killed after 600 s");
    }
}

#[test]
fn checks_verb_gives_the_reason_only() {
    let c = CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        reason: Some("cargo is installed".to_string()),
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "checks"), "cargo is installed");
}

#[test]
fn on_this_code_names_made_here_and_the_age_last() {
    let base = CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        ..CheckReport::default()
    };
    let full = CheckReport {
        level: Some("unit".to_string()),
        platform: Some("macos-arm64".to_string()),
        covers: vec!["store/".to_string()],
        here: true,
        age_seconds: Some(7200),
        ..base.clone()
    };
    let rows = [
        ("here", CheckReport { here: true, ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (made here)"),
        ("age", CheckReport { age_seconds: Some(90), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (1 min old)"),
        ("here and age", CheckReport { here: true, age_seconds: Some(0), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (made here; 0 s old)"),
        ("all", full, "on this code  receipt 3fa9c2e1b07d55a0  (unit; macos-arm64; covers store/; made here; 2 h old)"),
        ("failed, its reason last", CheckReport { verdict: Verdict::Receipt(R::Failed), platform: Some("linux-x86_64".to_string()), reason: Some("receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code".to_string()), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (linux-x86_64)  receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code"),
        ("neither", base, "on this code  receipt 3fa9c2e1b07d55a0"),
    ];
    let mut failures = Vec::new();
    for (name, check, expected) in rows {
        let got = check_detail(&check, "status");
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn disputed_names_its_tests_and_a_settled_answer_says_once_disputed() {
    let why = "receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code";
    let disputed = CheckReport { verdict: Verdict::Disputed, reason: Some(why.to_string()), ..CheckReport::default() };
    let settled = CheckReport {
        verdict: Verdict::Receipt(R::Proven),
        receipt: Some("3fa9c2e1b07d55a0".to_string()),
        settles: vec!["1111111111111111".to_string(), "2222222222222222".to_string()],
        ..CheckReport::default()
    };
    let rows = [
        ("rerun without dispute", "status", CheckReport { replaces: vec!["1111111111111111".into()], settles: vec![], ..settled.clone() }, "on this code  receipt 3fa9c2e1b07d55a0"),
        ("two named", "status", CheckReport { disputed: vec!["t_alpha".into(), "t_beta".into()], ..disputed.clone() }, "t_alpha, t_beta passed and failed on this code  receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code"),
        ("one named, no reason", "run", CheckReport { disputed: vec!["t_alpha".into()], reason: None, ..disputed.clone() }, "t_alpha passed and failed on this code"),
        ("none named", "run", CheckReport { reason: Some("why".into()), ..disputed.clone() }, "no test both passed and failed  why"),
        ("not counted, status", "status", CheckReport { not_counted: true, reason: Some("why".into()), ..disputed.clone() }, "not counted  why"),
        ("not counted, run, named test", "run", CheckReport { not_counted: true, disputed: vec!["t_alpha".into()], reason: Some("why".into()), ..disputed.clone() }, "not counted  why"),
        ("none named, no reason", "status", CheckReport { reason: None, ..disputed }, "no test both passed and failed"),
        ("on this code alone", "status", settled.clone(), "on this code  receipt 3fa9c2e1b07d55a0  (once disputed)"),
        ("on this code, last", "proven", CheckReport { platform: Some("macos-arm64".into()), ..settled.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (macos-arm64; once disputed)"),
        ("answered", "run", CheckReport { tests: counts(214, 0, 0), platform: Some("macos-arm64".into()), answered: true, ..settled.clone() }, "214 tests  receipt 3fa9c2e1b07d55a0, macos-arm64; nothing it covers has changed; not run again  once disputed"),
        ("ran", "run", CheckReport { tests: counts(3, 0, 2), ran_seconds: Some(7), receipt: None, ..settled.clone() }, "5 tests  ran 7 s  once disputed"),
        ("ran, caller_env differs", "run", CheckReport { tests: counts(3, 0, 2), ran_seconds: Some(7), receipt: None, caller_env: vec!["MODEL_DIR".into(), "TOKENIZER_DIR".into()], ..settled }, "5 tests  ran 7 s  once disputed  caller_env differs: MODEL_DIR, TOKENIZER_DIR"),
    ];
    let mut failures = Vec::new();
    for (name, verb, check, expected) in rows {
        let got = check_detail(&check, verb);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_flaky_check_shows_its_receipt_as_a_proven_one_does() {
    let flaky = CheckReport {
        verdict: Verdict::Receipt(R::Flaky),
        tests: counts(2, 0, 0),
        receipt: Some("8b21d04c7e11a3f2".into()),
        platform: Some("linux-x86_64".into()),
        ..CheckReport::default()
    };
    let rows = [
        ("not counted, answered", "run", CheckReport { tests: None, not_counted: true, answered: true, ..flaky.clone() }, "not counted  receipt 8b21d04c7e11a3f2, linux-x86_64; nothing it covers has changed; not run again"),
        ("not counted, ran", "run", CheckReport { tests: None, not_counted: true, ran_seconds: Some(3), ..flaky.clone() }, "not counted  ran 3 s"),
        ("not counted, status", "status", CheckReport { tests: None, not_counted: true, covers: vec!["src/".into()], ..flaky.clone() }, "on this code  receipt 8b21d04c7e11a3f2  (linux-x86_64; covers src/; not counted)"),
        ("not counted, proven", "proven", CheckReport { tests: None, not_counted: true, covers: vec!["src/".into()], ..flaky.clone() }, "on this code  receipt 8b21d04c7e11a3f2  (linux-x86_64; covers src/; not counted)"),
        ("run, answered", "run", CheckReport { answered: true, ..flaky.clone() }, "2 tests  receipt 8b21d04c7e11a3f2, linux-x86_64; nothing it covers has changed; not run again"),
        ("run, ran", "run", CheckReport { ran_seconds: Some(4), ..flaky.clone() }, "2 tests  ran 4 s"),
        ("status", "status", flaky.clone(), "on this code  receipt 8b21d04c7e11a3f2  (linux-x86_64)"),
    ];
    for (name, verb, check, expected) in rows {
        assert_eq!(check_detail(&check, verb), expected, "{name}");
    }
}
