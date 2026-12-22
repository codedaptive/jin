// codechi:test zit
#[allow(dead_code)]
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_receipt::{HeldTest, Receipt};
use cjin_store::{CallerEnv, CallerEnvValue::{Digest, Unset}, Observations, Receipts};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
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
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}

#[test]
fn plain_resave_drops_the_digest() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}

#[test]
fn caller_env_resave_drops_the_digest() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        let refused: CallerEnv = [("A=B".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert!(matches!(db.save_receipt_with_caller_env(&receipt, &refused), Err(e) if e.starts_with(cjin_store::REFUSED_RECEIPT)));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &env), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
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
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}

#[test]
fn delete() {
    both(|db| {
        let result = db.save_run(&run("k", "pass", &[])).unwrap();
        let receipt = proof(&result);
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        db.save_runs(&[run("k", "fail", &[])]).unwrap();
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        db.forget_test("a", &["k".into()]).unwrap();
        db.save_runs(&[run("k", "pass", &[])]).unwrap();
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}

#[test]
fn caller_env_name_with_equals_is_refused() {
    for (name, with_config) in [("=config_digest", false), ("A=B", false), ("=config_digest", true), ("A=B", true)] {
        both(|db| {
            let receipt = proof(name);
            let env: CallerEnv = [(name.into(), Digest("d1".into()))].into();
            let result = if with_config {
                db.save_receipt_with_config(&receipt, &env, "cfg1")
            } else {
                db.save_receipt_with_caller_env(&receipt, &env)
            };
            assert!(matches!(&result, Err(error) if error.starts_with(cjin_store::REFUSED_RECEIPT)),
                "name={name:?}, with_config={with_config}: {result:?}");
            assert_eq!(db.receipt(&receipt.id()), Ok(None));
            assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(None));
            assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
            let after = proof("after");
            let plain: CallerEnv = [("A".into(), Digest("d1".into()))].into();
            assert_eq!(db.save_receipt_with_caller_env(&after, &plain), Ok(after.id()));
        });
    }
}

#[test]
fn reserved_name_is_in_no_caller_env_read() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into())), ("B".into(), Unset)].into();
        let other_env: CallerEnv = [("C".into(), Digest("d2".into()))].into();
        let check = |expected: &CallerEnv, expected_keys: &[&str]| {
            let actual = db.caller_env_of_receipt(&receipt.id());
            let keys: Vec<_> = actual.as_ref().unwrap().as_ref().unwrap().keys().map(String::as_str).collect();
            assert!(keys.iter().all(|key| !key.contains('=')), "unexpected caller env keys: {keys:?}");
            assert_eq!(keys, expected_keys);
            assert_eq!(actual, Ok(Some(expected.clone())));
        };
        assert_eq!(db.save_receipt_with_config(&receipt, &env, "cfg1"), Ok(receipt.id()));
        check(&env, &["A", "B"]);
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        check(&env, &["A", "B"]);
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &other_env), Ok(receipt.id()));
        check(&other_env, &["C"]);
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}

#[test]
fn version_ten_upgrade_keeps_the_config_digest() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let receipt = proof(&db.save_run(&run("k", "pass", &[])).unwrap());
    let env: CallerEnv = [("SECRET_A".into(), Digest("hunter2-raw-value".into()))].into();
    let id = db.save_receipt_with_config(&receipt, &env, "c0ffee11").unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=10 WHERE kit_id='ccjin'; DROP TABLE IF EXISTS env_digest_pending;").unwrap();
    drop(sql);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    let expected: CallerEnv = [("SECRET_A".into(), Digest("9c693ac051d9fc2c70e629b2eeb5d181a9abb88e6bebe7babb3030957098073a".into()))].into();
    assert_eq!(db.config_digest_of_receipt(&id).unwrap(), Some("c0ffee11".into()));
    assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(expected));
}
