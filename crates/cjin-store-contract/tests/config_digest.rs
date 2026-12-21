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
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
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
        assert_eq!(db.save_receipt_with_commit(&with_env, &env, None, None), Ok(with_env.id()));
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
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, None, None), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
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
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(env)));
    });
}

#[test]
fn caller_env_resave_drops_the_digest() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        let refused: CallerEnv = [("A=B".into(), Digest("d2".into()))].into();
        let other_env: CallerEnv = [("C".into(), Digest("d3".into()))].into();
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
        let result = db.save_receipt_with_commit(&receipt, &refused, None, None);
        assert!(matches!(&result, Err(error) if error.starts_with(cjin_store::REFUSED_RECEIPT)), "{result:?}");
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(env)));
        assert_eq!(db.save_receipt_with_commit(&receipt, &other_env, None, None), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(other_env)));
    });
}

#[test]
fn caller_env_unchanged() {
    both(|db| {
        let receipt = proof("one");
        let env: CallerEnv = [("A".into(), Digest("d1".into())), ("B".into(), Unset)].into();
        let other_env: CallerEnv = [("C".into(), Digest("d2".into()))].into();
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(env)));
        assert_eq!(db.save_receipt_with_commit(&receipt, &other_env, None, None), Ok(receipt.id()));
        assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(Some(other_env)));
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
                db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None)
            } else {
                db.save_receipt_with_commit(&receipt, &env, None, None)
            };
            assert!(matches!(&result, Err(error) if error.starts_with(cjin_store::REFUSED_RECEIPT)),
                "name={name:?}, with_config={with_config}: {result:?}");
            assert_eq!(db.receipt(&receipt.id()), Ok(None));
            assert_eq!(db.caller_env_of_receipt(&receipt.id()), Ok(None));
            assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
            let after = proof("after");
            let plain: CallerEnv = [("A".into(), Digest("d1".into()))].into();
            assert_eq!(db.save_receipt_with_commit(&after, &plain, None, None), Ok(after.id()));
        });
    }
}

fn no_reserved_name(db: &dyn cjin_store::Store, id: &str, expected: &CallerEnv, digest: Option<&str>) {
    let read = db.caller_env_of_receipt(id);
    assert_eq!(read, Ok(Some(expected.clone())));
    assert!(read.unwrap().unwrap().keys().all(|name| !name.contains('=')));
    assert_eq!(db.config_digest_of_receipt(id), Ok(digest.map(String::from)));
}

#[test]
fn no_caller_env_read_shows_the_reserved_name() {
    let first: CallerEnv = [("A".into(), Digest("d1".into())), ("B".into(), Unset)].into();
    let second: CallerEnv = [("C".into(), Digest("d2".into()))].into();
    let empty = CallerEnv::new();
    let steps = |db: &dyn cjin_store::Store| {
        let result = db.save_run(&run("k", "pass", &[])).unwrap();
        let receipt = proof(&result);
        let id = receipt.id();
        assert_eq!(db.save_receipt_with_commit(&receipt, &first, Some("cfg1"), None), Ok(id.clone()));
        no_reserved_name(db, &id, &first, Some("cfg1"));
        assert_eq!(db.save_receipt_with_commit(&receipt, &second, None, None), Ok(id.clone()));
        no_reserved_name(db, &id, &second, None);
        assert_eq!(db.save_receipt_with_commit(&receipt, &second, Some("cfg1"), None), Ok(id.clone()));
        assert_eq!(db.save_receipt(&receipt), Ok(id.clone()));
        no_reserved_name(db, &id, &second, None);
        assert_eq!(db.save_receipt_with_commit(&receipt, &empty, Some("cfg2"), None), Ok(id.clone()));
        no_reserved_name(db, &id, &empty, Some("cfg2"));
        db.prune(&support::prune()).unwrap();
        no_reserved_name(db, &id, &empty, Some("cfg2"));
        id
    };
    steps(&store_memory::Memory::default());
    let dir = tempfile::tempdir().unwrap();
    let id = steps(&cjin_store_db::open_store(dir.path(), "proof", ccsrv_db::OpenMode::Write).unwrap());
    let reopened = cjin_store_db::open_store(dir.path(), "proof", ccsrv_db::OpenMode::ReadOnly).unwrap();
    no_reserved_name(&reopened, &id, &empty, Some("cfg2"));
}

#[test]
fn delete() {
    both(|db| {
        let result = db.save_run(&run("k", "pass", &[])).unwrap();
        let receipt = proof(&result);
        let env: CallerEnv = [("A".into(), Digest("d1".into()))].into();
        assert_eq!(db.save_receipt_with_commit(&receipt, &env, Some("cfg1"), None), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(Some("cfg1".into())));
        db.save_runs(&[run("k", "fail", &[])]).unwrap();
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
        db.forget_test("a", &["k".into()]).unwrap();
        db.save_runs(&[run("k", "pass", &[])]).unwrap();
        assert_eq!(db.save_receipt(&receipt), Ok(receipt.id()));
        assert_eq!(db.config_digest_of_receipt(&receipt.id()), Ok(None));
    });
}
