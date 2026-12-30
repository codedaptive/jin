// codechi:test zit
use cjin_store::{SavedRun, StoredOutcome, SKIPPED};
mod support;
use support::{both_kinds, read, run};

#[test]
fn save_run_judges_skips_by_the_declared_name_in_the_test_id() {
    let output = "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n";
    both_kinds(|_, store| {
        for (test, expected, stored) in [
            ("rs:a/test/target::skip", SKIPPED, StoredOutcome::Skip),
            ("py:a/test_x.py::skip", "error", StoredOutcome::Result("error".into())),
        ] {
            let id = store.save_run(&SavedRun { test, output, ..run("key", "error", &[]) }, &[]).unwrap();
            let seen = store.observations_of(&[test.into()]).unwrap();
            assert_eq!(read(&seen[&(test.into(), "key".into())])[0].outcome, expected, "{test}");
            assert_eq!(store.observation_of(&id).unwrap().unwrap().outcome, stored, "{test}");
        }
    });
}

#[test]
fn forget_test_keeps_a_pass_beside_a_legacy_skip() {
    both_kinds(|plain, store| {
        let test = "sw:a";
        let output = "the test was skipped when run, so it proves nothing";
        let pass = plain.save_run(&SavedRun { test, ..run("key", "pass", &[]) }, &[]).unwrap();
        let legacy = plain.save_run(&SavedRun { test, output, ..run("key", "error", &[]) }, &[]).unwrap();
        assert_eq!(plain.observation_of(&legacy).unwrap().unwrap().outcome, StoredOutcome::Result("error".into()));
        assert_eq!(store.observation_of(&legacy).unwrap().unwrap().outcome, StoredOutcome::Skip);
        assert_eq!(store.forget_test(test, &["key".into()], None).unwrap(), 0);
        assert_eq!(store.observation_of(&pass).unwrap().unwrap().outcome, StoredOutcome::Result("pass".into()));
    });
}
