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
                assert_eq!(again.ran.iter().map(|run| (run.case.id.clone(), run.outcome.clone())).collect::<Vec<_>>(),
                    skipped.map(|file| (id(file), "skipped".to_string())), "{}", again.text());
                assert!(again.refusal.is_none(), "{}", again.text());
                assert!(!again.findings.iter().any(|finding| finding.contains("is not trusted")), "{}", again.text());
                assert!(!again.text().contains("did not pass"), "{}", again.text());
                repo.base.insert("a/src.py".into(), "2".into());
                let (steady, proved) = repo.prove("zit", Some("a"), false, false);
                assert!(proved.is_ok(), "{proved:?} {}", steady.text());
                assert_eq!(steady.exit, 0, "{}", steady.text());
                assert!(steady.ran.is_empty(), "{:?} {}", steady.ran.iter().map(|run| (&run.case.id, &run.why)).collect::<Vec<_>>(), steady.text());
                assert!(steady.refusal.is_none(), "{}", steady.text());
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

macro_rules! cargo_ignored_line {
    ($($name:ident: ($output:expr, $outcome:expr, $exit:expr, $stored:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            use cjin_store::Observations;
            let test = "rs:a/test/target::m::t";
            let file = "a/src/cargo_test.rs";
            let mut repo = Repo::new();
            repo.inline.insert(test.into(), file.into());
            repo.declared.push((file.into(), "zut".into()));
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            repo.outcomes.insert(test.into(), "error".into());
            repo.outputs.insert(test.into(), $output.into());
            repo.edit(file, "2");
            let (report, proved) = repo.prove("zut", Some("a"), false, false);
            let text = report.text();
            assert!(proved.is_ok(), "{proved:?}: {text}");
            assert_eq!(report.exit, $exit, "{text}");
            assert!(report.ran.iter().any(|run| run.case.id == test && run.outcome == $outcome), "{text}");
            assert_eq!(!repo.store.observations_of(&[test.into()]).unwrap().is_empty(), $stored, "{text}");
            if $exit == 0 {
                assert!(text.contains("skipped") && text.contains(test), "{text}");
                assert!(!text.contains("did not pass"), "{text}");
            } else {
                assert!(text.lines().last().is_some_and(|line| line.starts_with("ran error ") && line.ends_with(test)), "{text}");
            }
        })+
    };
}

cargo_ignored_line! {
    cargo_own_ignored: ("test m::t ... ignored", "skipped", 0, true),
    cargo_other_ignored: ("test other::u ... ignored\ntest m::t ... FAILED", "error", 1, true),
}

#[test]
fn stored_legacy_skip_is_not_a_reason_to_run() {
    use cjin_store::{Observations, SavedRun};
    for (test, cargo, output, skipped) in [
        ("rs:a/test/target::m::t".to_string(), true, "test m::t ... ignored\n\ntest result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n", true),
        (id("a/test_two.py"), false, "the runner did not run exactly one test: 1 skipped", true),
        ("rs:a/test/target::m::t".to_string(), true, "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s", true),
        ("rs:a/test/target::m::t".to_string(), true, "\nrunning 1 test\ntest m::t ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n", true),
        ("rs:a/test/target::m::t".to_string(), true, "test m::t ... FAILED", false),
    ] {
        let mut repo = Repo::new();
        if cargo {
            let file = "a/src/cargo_test.rs";
            repo.inline.insert(test.clone(), file.into());
            repo.declared.push((file.into(), "zut".into()));
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            repo.outcomes.insert(test.clone(), "pass".into());
        }
        repo.store.save_run(&SavedRun {
            test: &test, key: "current", rows: &[], duration_ms: Some(1), platform: "test", outcome: "error", reason: None,
            output, caller: "prove", group: None,
        }, &[]).unwrap();
        let (report, proved) = repo.prove(if cargo { "zut" } else { "zit" }, Some("a"), false, false);
        let text = report.text();
        assert!(proved.is_ok(), "{output}: {proved:?} {text}");
        assert_eq!(report.exit, 0, "{output}: {text}");
        if skipped {
            assert!(report.ran.is_empty() && report.answered.is_empty(), "{output}: {text}");
            assert!(!text.contains("has a stored") && !text.contains("did not pass"), "{output}: {text}");
            assert!(!text.contains("not a pass"), "{output}: {text}");
            assert!(text.contains("nothing to prove"), "{output}: {text}");
        } else {
            assert!(report.ran.iter().any(|run| run.case.id == test), "{output}: {text}");
        }
    }
}
