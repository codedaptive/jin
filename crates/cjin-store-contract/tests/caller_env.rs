// codechi:test zit
mod support;
use cjin_receipt::{HeldTest, Receipt};
use cjin_rows::Row;
use cjin_store::{caller_env, CallerEnv, CallerEnvValue::{Digest, Unset}, UNSET};
use support::{both, run};

fn proof(result: &str) -> Receipt {
    Receipt::new("repo".into(), "zut".into(), "h".into(),
        [("a.rs".to_string(), "h".to_string())].into(), [("/data/x".to_string(), "9".to_string())].into(),
        vec![HeldTest { test: "a".into(), result: result.into(), outcome: "pass".into() }], vec![]).unwrap()
}

#[test]
fn receipt_caller_env_is_saved_and_read_back() {
    both(|db| {
        let result = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let receipt = proof(&result);
        let env: CallerEnv = [
            ("A".into(), Digest("d1".into())),
            ("B".into(), Unset),
            ("C".into(), Digest("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into())),
        ].into();
        let id = db.save_receipt_with_caller_env(&receipt, &env).unwrap();
        assert_eq!(id, receipt.id());
        assert_eq!(db.receipt(&id).unwrap(), Some(receipt));
        let saved = db.caller_env_of_receipt(&id).unwrap().unwrap();
        assert_eq!(saved, env);
        assert_ne!(saved["B"], saved["C"]);
    });
}

#[test]
fn missing_receipt_env_rows_mean_older_than_the_name() {
    both(|db| {
        let first = proof("first");
        db.save_receipt(&first).unwrap();
        assert_eq!(db.caller_env_of_receipt(&first.id()).unwrap(), Some(CallerEnv::new()));
        let second = proof("second");
        db.save_receipt_with_caller_env(&second, &[("A".into(), Digest("d1".into()))].into()).unwrap();
        assert_eq!(db.caller_env_of_receipt(&second.id()).unwrap(), Some([("A".into(), Digest("d1".into()))].into()));
        let unset = proof("unset");
        db.save_receipt_with_caller_env(&unset, &[("A".into(), Unset)].into()).unwrap();
        let absent = db.caller_env_of_receipt(&first.id()).unwrap().unwrap();
        let explicitly_unset = db.caller_env_of_receipt(&unset.id()).unwrap().unwrap();
        assert_eq!(absent.get("A"), None);
        assert_eq!(explicitly_unset.get("A"), Some(&Unset));
        assert_ne!(absent, explicitly_unset);
        assert_eq!(db.caller_env_of_receipt("never-stored").unwrap(), None);
    });
}

#[test]
fn resaving_receipt_replaces_its_caller_env() {
    both(|db| {
        let receipt = proof("one");
        let before = [("A".into(), Digest("d1".into())), ("B".into(), Digest("d2".into()))].into();
        let after: CallerEnv = [("A".into(), Digest("d3".into()))].into();
        let id = db.save_receipt_with_caller_env(&receipt, &before).unwrap();
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &after).unwrap(), id);
        assert_eq!(id, receipt.id());
        assert_eq!(db.receipt_for("repo", "zut", "h").unwrap(), Some(receipt));
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(after));
    });
}

#[test]
fn plain_resave_keeps_receipt_caller_env() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        let id = db.save_receipt_with_caller_env(&receipt, &env).unwrap();
        assert_eq!(db.save_receipt(&receipt).unwrap(), id);
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(env));
    });
}

#[test]
fn removed_receipt_does_not_recover_old_caller_env() {
    both(|db| {
        let result = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let receipt = proof(&result);
        let env = [("A".into(), Digest("d1".into()))].into();
        let id = db.save_receipt_with_caller_env(&receipt, &env).unwrap();
        db.save_runs(&[run("k", "fail", &[])], &[]).unwrap();
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), None);
        db.forget_test("a", &["k".into()], None).unwrap();
        db.save_runs(&[run("k", "pass", &[])], &[]).unwrap();
        assert_eq!(db.save_receipt(&receipt).unwrap(), id);
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(CallerEnv::new()));
    });
}

#[test]
fn saved_result_rows_expose_caller_env() {
    both(|db| {
        let rows = [Row::new(cjin_rows::ENV, "A", UNSET), Row::new(cjin_rows::ENV, "B", "d1"),
            Row::new("wt", "file", "hash")];
        db.save_runs(&[run("k", "pass", &rows)], &[]).unwrap();
        let saved = db.registrations_of(&["a".into()]).unwrap();
        let expected: CallerEnv = [("A".into(), Unset), ("B".into(), Digest("d1".into()))].into();
        assert_eq!(caller_env(&saved.by_test["a"]["k"]), expected);
    });
}
