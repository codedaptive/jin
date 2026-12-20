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
fn config_digest_round_trip() {
    both(|db| {
        let receipt = proof(&db.save_run(&run("k", "pass", &[])).unwrap());
        let id = db.save_receipt_with_config(&receipt, &CallerEnv::new(), "c0ffee11").unwrap();
        assert_eq!(id, receipt.id());
        assert_eq!(db.config_digest_of_receipt(&id).unwrap(), Some("c0ffee11".into()));
    });
}

#[test]
fn config_digest_absent() {
    both(|db| {
        let first = proof("first");
        let second = proof("second");
        let first_id = db.save_receipt(&first).unwrap();
        let second_id = db.save_receipt_with_caller_env(&second, &CallerEnv::new()).unwrap();
        for id in [&first_id, &second_id, &"never-stored".to_string()] {
            assert_eq!(db.config_digest_of_receipt(id).unwrap(), None, "{id}");
        }
    });
}

#[test]
fn config_digest_resave() {
    both(|db| {
        let receipt = proof(&db.save_run(&run("k", "pass", &[])).unwrap());
        let id = db.save_receipt(&receipt).unwrap();
        assert_eq!(db.save_receipt_with_config(&receipt, &CallerEnv::new(), "c0ffee11").unwrap(), id);
        assert_eq!(db.config_digest_of_receipt(&id).unwrap(), Some("c0ffee11".into()));
    });
}

#[test]
fn config_digest_keeps_caller_env_unchanged() {
    both(|db| {
        let receipt = proof(&db.save_run(&run("k", "pass", &[])).unwrap());
        let env: CallerEnv = [("A".into(), Digest("d1".into())), ("B".into(), Unset)].into();
        let id = db.save_receipt_with_config(&receipt, &env, "c0ffee11").unwrap();
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(env));
        let updated: CallerEnv = [("A".into(), Digest("d2".into()))].into();
        assert_eq!(db.save_receipt_with_caller_env(&receipt, &updated).unwrap(), id);
        assert_eq!(db.caller_env_of_receipt(&id).unwrap(), Some(updated));
        assert_eq!(db.config_digest_of_receipt(&id).unwrap(), Some("c0ffee11".into()));
    });
}

#[test]
fn config_digest_is_deleted_with_receipt() {
    both(|db| {
        let receipt = proof(&db.save_run(&run("k", "pass", &[])).unwrap());
        let id = db.save_receipt_with_config(&receipt, &CallerEnv::new(), "c0ffee11").unwrap();
        db.save_runs(&[run("k", "fail", &[])]).unwrap();
        assert_eq!(db.config_digest_of_receipt(&id).unwrap(), None);
        db.forget_test("a", &["k".into()]).unwrap();
        db.save_runs(&[run("k", "pass", &[])]).unwrap();
        assert_eq!(db.save_receipt(&receipt).unwrap(), id);
        assert_eq!(db.config_digest_of_receipt(&id).unwrap(), None);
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
