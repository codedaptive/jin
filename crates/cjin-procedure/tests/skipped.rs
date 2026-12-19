// codechi:test rit
mod stand_ins;

use cjin_store::Receipts;
use stand_ins::{id, Repo};

macro_rules! prove_skipped {
    ($($name:ident: ($outcome:expr, $why:expr, $output:expr, $exit:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            let skipped = ["a/test_skip_one.py", "a/test_skip_two.py"];
            for file in skipped {
                repo.states.insert(file.into(), "1".into());
                repo.base.insert(file.into(), "1".into());
                repo.declared.push((file.into(), "zit".into()));
                repo.reaches.get_mut("a/src.py").unwrap().push(file.into());
                repo.outcomes.insert(id(file), $outcome.into());
                repo.reasons.insert(id(file), $why.into());
                repo.outputs.insert(id(file), $output.into());
            }
            repo.edit("a/src.py", "2");
            let (report, proved) = repo.prove("zit", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            assert_eq!(report.exit, $exit, "{}", report.text());
            if $exit == 0 {
                let text = report.text();
                assert!(!text.contains("did not pass"), "{text}");
                assert!(report.refusal.is_none(), "{text}");
                assert!(report.findings.iter().any(|f| f.starts_with("zone:a zit holds; receipt ")), "{text}");
                let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
                assert!(!receipt.complete, "{text}");
                assert_eq!(receipt.tests.iter().map(|t| t.test.clone()).collect::<Vec<_>>(), [id("a/test_two.py")], "{text}");
                let lines: Vec<_> = text.lines().filter(|line| line.contains("skipped") && skipped.iter().all(|file| line.contains(&id(file)))).collect();
                assert_eq!(lines.len(), 1, "{text}");
                assert!(lines[0].split_whitespace().any(|word| word.trim_matches(|c: char| !c.is_ascii_digit()) == "2"), "{text}");
                let (again, proved) = repo.prove("zit", Some("a"), false, false);
                assert!(proved.is_ok(), "{proved:?} {}", again.text());
                assert_eq!(again.exit, 0, "{}", again.text());
                assert!(again.ran.is_empty(), "{}", again.text());
                assert!(again.refusal.is_none(), "{}", again.text());
                assert!(!again.text().contains("has a stored"), "{}", again.text());
                assert!(!again.text().contains("did not pass"), "{}", again.text());
            }
        })+
    };
}

prove_skipped! {
    skipped_outcome: ("skipped", "", "", 0),
    legacy_skip_error: ("error", "the runner did not run exactly one test: 1 skipped in 0.01s", "============================== 1 skipped in 0.01s ==============================", 0),
    lone_skip_without_timing: ("error", "the runner did not run exactly one test: 1 skipped", "the runner did not run exactly one test: 1 skipped", 0),
    genuine_error: ("error", "boom", "", 1),
    mixed_error_and_skip: ("error", "the runner did not run exactly one test: 1 error, 1 skipped in 0.01s", "============================== 1 error, 1 skipped in 0.01s ==============================", 1),
}

#[test]
fn stored_legacy_skip_is_not_a_reason_to_run() {
    use cjin_store::{Observations, SavedRun};
    for output in [
        "=== 1 skipped in 0.01s ===",
        "the runner did not run exactly one test: 1 skipped",
    ] {
        let repo = Repo::new();
        let test = id("a/test_two.py");
        repo.store.save_run(&SavedRun {
            test: &test, key: "current", rows: &[], duration_ms: 1, platform: "test", outcome: "error",
            output, caller: "prove", group: None,
        }).unwrap();
        let (report, proved) = repo.prove("zit", Some("a"), false, false);
        let text = report.text();
        assert!(proved.is_ok(), "{output}: {proved:?} {text}");
        assert_eq!(report.exit, 0, "{output}: {text}");
        assert!(report.ran.is_empty() && report.answered.is_empty(), "{output}: {text}");
        assert!(!text.contains("has a stored") && !text.contains("did not pass"), "{output}: {text}");
        assert!(!text.contains("not a pass"), "{output}: {text}");
        assert!(text.contains("nothing to prove"), "{output}: {text}");
    }
}

macro_rules! stored_legacy_cargo_error {
    ($($name:ident: ($output:expr, $skipped:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            use cjin_store::{Observations, SavedRun};
            let mut repo = Repo::new();
            let file = "a/tests/legacy.rs";
            let test = "rs:a/test/legacy::works".to_string();
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            repo.declared.push((file.into(), "zit".into()));
            repo.outcomes.insert(test.clone(), "pass".into());
            repo.store.save_run(&SavedRun {
                test: &test, key: "cargo-v3:current", rows: &[], duration_ms: 1, platform: "test", outcome: "error",
                output: $output, caller: "prove", group: None,
            }).unwrap();
            let (report, proved) = repo.prove("zit", Some("a"), false, false);
            assert!(proved.is_ok(), "{proved:?} {}", report.text());
            let text = report.text();
            assert!(report.ran.is_empty(), "{text}");
            if $skipped {
                assert_eq!(report.exit, 0, "{text}");
                assert!(report.answered.is_empty(), "{text}");
                assert!(!text.contains("has a stored"), "{text}");
                assert!(text.contains("nothing to prove"), "{text}");
            } else {
                assert_eq!(report.exit, 1, "{text}");
                assert_eq!(report.answered.iter().map(|(case, answer)| (case.id.as_str(), answer.outcome.as_str())).collect::<Vec<_>>(),
                    [(test.as_str(), "error")], "{text}");
                assert!(!text.contains("nothing to prove"), "{text}");
            }
        })+
    };
}

stored_legacy_cargo_error! {
    stored_legacy_cargo_summary_is_not_a_result: ("the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s", true),
    stored_legacy_cargo_output_is_not_a_result: ("\nrunning 1 test\ntest m::t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n", true),
    stored_legacy_cargo_own_ignored_is_not_a_result: ("test a::legacy ... ignored", true),
    stored_legacy_cargo_sibling_ignore_answers_error: ("running 2 tests\ntest m::other ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s", false),
}
