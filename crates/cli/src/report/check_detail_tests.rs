use super::check_detail::check_detail;
use super::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

fn counts(passed: u64, failed: u64, skipped: u64) -> Option<TestCounts> {
    Some(TestCounts { passed, failed, skipped })
}

#[test]
fn check_detail_shows_failed_run_reasons() {
    let rows = [
        ("ran", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), ran_seconds: Some(3), ..CheckReport::default() }, "the build failed: error: x  ran 3 s"),
        ("counts", CheckReport { verdict: Verdict::Receipt(R::Failed), tests: counts(0, 1, 0), reason: Some("the build failed: error: x".into()), ran_seconds: Some(1), ..CheckReport::default() }, "1 test, 1 failed  the build failed: error: x  ran 1 s"),
        ("newline", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: a\nb".into()), ran_seconds: Some(3), ..CheckReport::default() }, "the build failed: a; b  ran 3 s"),
        ("answered", CheckReport { verdict: Verdict::Receipt(R::Failed), reason: Some("the build failed: error: x".into()), receipt: Some("8b21d04c7e11a3f2".into()), answered: true, ..CheckReport::default() }, "the build failed: error: x  receipt 8b21d04c7e11a3f2; nothing it covers has changed; not run again"),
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
    assert_eq!(check_detail(&c, "run"), "ran 12 s");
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
fn unproven_names_every_changed_file() {
    let c = CheckReport {
        receipt: Some("8b21d04c7e11a3f2".to_string()),
        changed: vec!["a.rs".to_string(), "b.rs".to_string()],
        receipt_verdict: Some(Verdict::Receipt(R::Proven)),
        ..CheckReport::default()
    };
    assert_eq!(check_detail(&c, "status"), "a.rs, b.rs changed since receipt 8b21d04c7e11a3f2 (proven)");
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
fn on_this_code_names_made_here_the_age_and_the_signature_last() {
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
        ("all", full.clone(), "on this code  receipt 3fa9c2e1b07d55a0  (unit; macos-arm64; covers store/; made here; 2 h old)"),
        ("signature alone", CheckReport { signature: Some("unsigned".to_string()), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (unsigned)"),
        ("signature after the age", CheckReport { age_seconds: Some(90), signature: Some("signed".to_string()), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (1 min old; signed)"),
        ("all and a signature", CheckReport { signature: Some("bad signature: no such key".to_string()), ..full }, "on this code  receipt 3fa9c2e1b07d55a0  (unit; macos-arm64; covers store/; made here; 2 h old; bad signature: no such key)"),
        ("failed, signature", CheckReport { verdict: Verdict::Receipt(R::Failed), signature: Some("untrusted key".to_string()), ..base.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (untrusted key)"),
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
        replaces: vec!["1111111111111111".to_string(), "2222222222222222".to_string()],
        ..CheckReport::default()
    };
    let rows = [
        ("two named", "status", CheckReport { disputed: vec!["t_alpha".into(), "t_beta".into()], ..disputed.clone() }, "t_alpha, t_beta passed and failed on this code  receipts 1111111111111111 (proven, macos-arm64), 2222222222222222 (failed, macos-arm64) disagree on this code"),
        ("one named, no reason", "run", CheckReport { disputed: vec!["t_alpha".into()], reason: None, ..disputed.clone() }, "t_alpha passed and failed on this code"),
        ("none named", "run", CheckReport { reason: Some("why".into()), ..disputed.clone() }, "no test both passed and failed  why"),
        ("none named, no reason", "status", CheckReport { reason: None, ..disputed }, "no test both passed and failed"),
        ("on this code alone", "status", settled.clone(), "on this code  receipt 3fa9c2e1b07d55a0  (once disputed)"),
        ("on this code, last", "proven", CheckReport { platform: Some("macos-arm64".into()), signature: Some("signed".into()), ..settled.clone() }, "on this code  receipt 3fa9c2e1b07d55a0  (macos-arm64; signed; once disputed)"),
        ("answered", "run", CheckReport { tests: counts(214, 0, 0), platform: Some("macos-arm64".into()), answered: true, ..settled.clone() }, "214 tests  receipt 3fa9c2e1b07d55a0, macos-arm64; nothing it covers has changed; not run again  once disputed"),
        ("ran", "run", CheckReport { tests: counts(3, 0, 2), ran_seconds: Some(7), receipt: None, ..settled }, "5 tests  ran 7 s  once disputed"),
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
