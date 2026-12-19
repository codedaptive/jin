// codechi:test rit
use super::*;
use cjin_store::{History, Observations, SavedRun};

fn seed(fixture: &Fixture, test: &str, outcomes: &[(&str, &str)], output: &str) {
    let db = fixture.store();
    for (key, outcome) in outcomes {
        let run = SavedRun {
            test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output, caller: "test", group: None,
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
        seed(&fixture, test, outcomes, "");
        let out = forget(&fixture, test);
        assert_eq!(out.status.code(), Some(if cleared { 0 } else { 4 }), "{test}: {out:?}");
        let left = fixture.store().observations_of(&[test.to_string()]).unwrap();
        assert_eq!(left.is_empty(), cleared, "{test}");
        if !cleared {
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains("forget clears only an error or a dispute"), "{out:?}");
            assert_eq!(
                stderr.lines().rfind(|line| !line.is_empty()),
                Some("tool fault: not-forgettable; slower path: prove after the change"),
                "{test}"
            );
        }
    }
}

#[test]
fn forget_without_because_reports_usage() {
    let fixture = Fixture::new();
    let out = fixture.command().args(["forget", "p:x"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).lines().rfind(|line| !line.is_empty()),
        Some("tool fault: usage; slower path: cjin forget --help")
    );
}

#[test]
fn forget_changes_nothing_without_a_result() {
    let fixture = Fixture::new();
    seed(&fixture, "p:skip", &[("k", "error")], "the runner did not run exactly one test: 1 skipped in 0.01s");
    for (test, remaining) in [("p:skip", 1), ("p:missing", 0)] {
        let out = forget(&fixture, test);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("has no result"), "{out:?}");
        let db = fixture.store();
        assert_eq!(db.observations_of(&[test.to_string()]).unwrap().len(), remaining, "{test}");
        assert!(db.findings().unwrap().is_empty(), "{test}");
    }
}

#[test]
fn forget_clears_the_error_and_leaves_a_skip_beside_it() {
    let fixture = Fixture::new();
    let test = "p:mixed";
    seed(&fixture, test, &[("k", "error"), ("other", "skipped")], "");
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observations"), "{out:?}");
    let left = fixture.store().observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>(), ["other"]);
}

#[test]
fn forget_never_combines_results_recorded_for_different_code_into_a_dispute() {
    let fixture = Fixture::new();
    let file = "crates/cjin/Cargo.toml";
    let top = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap().top;
    let now = cjin_rows::blob_id(&std::fs::read(top.join(file)).unwrap());
    let db = fixture.store();
    let test = "p:claimed";
    for (key, hash, outcome) in [("before", "an earlier content", "pass"), ("now", now.as_str(), "fail")] {
        let rows = [cjin_rows::Row::new(cjin_rows::CLAIM, file, hash)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(4), "a pass of other code and a failure of this code made a dispute: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store().observations_of(&[test.to_string()]).unwrap().len(), 2);
}

#[test]
fn forget_needs_every_claim_the_newest_result_carries_before_it_combines_results() {
    let fixture = Fixture::new();
    let top = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap().top;
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(top.join(file)).unwrap()));
    let (a, b) = (claim("crates/cjin/Cargo.toml"), claim("crates/cjin-procedure/Cargo.toml"));
    let db = fixture.store();
    let test = "p:wider";
    for (key, rows, outcome) in [("older", vec![a.clone()], "pass"), ("newer", vec![a, b], "fail")] {
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, test);
    assert_eq!(out.status.code(), Some(4), "a pass that never saw a file disputed a failure that did: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store().observations_of(&[test.to_string()]).unwrap().len(), 2);
}
