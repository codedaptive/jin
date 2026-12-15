//! `forget` clears only an error or a dispute.
use super::*;
use cjin_store::{Observations, SavedRun};

fn seed(fixture: &Fixture, test: &str, outcomes: &[&str]) {
    let db = fixture.store();
    for outcome in outcomes {
        let run = SavedRun {
            test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        };
        db.save_run(&run).unwrap();
    }
}

fn forget(fixture: &Fixture, test: &str) -> std::process::Output {
    fixture.command().args(["forget", test, "--because", "flaky machine"]).output().unwrap()
}

#[test]
fn forget_clears_an_error_or_a_dispute_and_never_a_pass_or_a_failure() {
    let fixture = Fixture::new();
    for (test, outcomes, cleared) in [
        ("p:error", &["error"][..], true),
        ("p:disputed", &["pass", "fail"], true),
        ("p:fail", &["fail"], false),
        ("p:pass", &["pass"], false),
    ] {
        seed(&fixture, test, outcomes);
        let out = forget(&fixture, test);
        assert_eq!(out.status.code(), Some(if cleared { 0 } else { 3 }), "{test}: {out:?}");
        let left = fixture.store().observations_of(&[test.to_string()]).unwrap();
        assert_eq!(left.is_empty(), cleared, "{test}");
        if !cleared {
            assert!(String::from_utf8_lossy(&out.stderr).contains("forget clears only an error or a dispute"), "{out:?}");
        }
    }
}
