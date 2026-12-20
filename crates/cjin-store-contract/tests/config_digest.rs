// codechi:test zit
mod support;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{CallerEnv, CallerEnvValue::{Digest, Unset}};
use support::{both, run};

fn proof(result: &str) -> Receipt {
    Receipt::new("repo".into(), "zut".into(), "h".into(),
        [("a.rs".to_string(), "h".to_string())].into(), [("/data/x".to_string(), "9".to_string())].into(),
        vec![HeldTest { test: "a".into(), result: result.into(), outcome: "pass".into() }], vec![]).unwrap()
}

#[test]
fn round_trip() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
    });
}

#[test]
fn absent() {
    both(|db| {
        let plain = proof("plain");
        let with_env = proof("with-env");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt(&plain), Ok(plain.id()));
        assert_eq!(db.save_receipt_with_caller_env(&with_env, &env), Ok(with_env.id()));
        for id in [plain.id(), with_env.id(), "never-stored".into()] {
            assert_eq!(db.config_digest_of_receipt(&id), Ok(None));
        }
    });
}

#[test]
fn resave() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &env), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
    });
}

#[test]
fn caller_env_unchanged() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into())), ("B".into(), Unset)].into();
        let other_env: CallerEnv = [("C".into(), Digest("d2".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(env)));
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &other_env), Ok(receipt.id()));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(other_env)));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
    });
}

#[test]
fn delete() {
    both(|db| {
        let result = db.save_run(&run("k", "pass", &[])).unwrap();
        let receipt = proof(&result);
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        db.save_runs(&[run("k", "fail", &[])]).unwrap();
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        db.forget_test("a", &["k".into()]).unwrap();
        db.save_runs(&[run("k", "pass", &[])]).unwrap();
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}
