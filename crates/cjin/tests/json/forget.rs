// codechi:test rit
//! `forget` clears only an error or a dispute.
use super::*;
use cjin_store::{Observations, SavedRun};

fn seed(fixture: &Fixture, test: &str, outcomes: &[(&str, &str)]) {
    let db = fixture.store();
    for (key, outcome) in outcomes {
        let run = SavedRun {
            test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        };
        db.save_run(&run).unwrap();
    }
}

fn forget(fixture: &Fixture, test: &str) -> std::process::Output {
    fixture.command().args(["forget", test, "--because", "flaky machine"]).output().unwrap()
}

#[test]
fn forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute() {
    let fixture = Fixture::new();
    for (test, outcomes, cleared) in [
        ("p:error", &[("k", "error")][..], true),
        ("p:disputed", &[("k", "pass"), ("k", "fail")], true),
        ("p:split", &[("k", "pass"), ("other", "fail")], true),
        ("p:fail", &[("k", "fail"), ("other", "fail")], false),
        ("p:pass", &[("k", "pass")], false),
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
