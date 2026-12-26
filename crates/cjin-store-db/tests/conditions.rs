// codechi:test zit
use ccsrv_db::{persistence_kit::SchemaDeclaration, Db, DbError, OpenMode};
use cjin_store_db::{open_store, store_path};

#[test]
fn existing_version_reopens_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let id = "proof";
    let path = store_path(dir.path(), id);
    assert_eq!(path, dir.path().join("proof.db"));
    drop(open_store(dir.path(), id, id, OpenMode::Write).unwrap());
    assert!(path.exists());
    open_store(dir.path(), id, id, OpenMode::ReadOnly).unwrap();
}
#[test]
fn future_jin_schema_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let id = "future";
    drop(open_store(dir.path(), "current", "current", OpenMode::Write).unwrap());
    let oldest = SchemaDeclaration::new("ccjin", 1, vec![]);
    let Err(DbError::Newer { found: current, .. }) = Db::open(&store_path(dir.path(), "current"), &oldest, OpenMode::ReadOnly) else {
        panic!("a store this Jin writes reads as newer than schema 1");
    };
    let schema = SchemaDeclaration::new("ccjin", current + 1, vec![]);
    drop(Db::open(&store_path(dir.path(), id), &schema, OpenMode::Write).unwrap());
    for mode in [OpenMode::Write, OpenMode::ReadOnly] {
        let message = open_store(dir.path(), id, id, mode).err().expect("future schema").to_string();
        assert!(message.contains("newer"), "{message}");
    }
}

#[test]
fn only_an_unfinished_proof_announces_a_continuation() {
    use cjin_store::{History, Invocation};
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "batch", "batch", OpenMode::Write).unwrap();
    assert!(!db.continuing_proof().unwrap());
    for (kind, refused, answered, ran, more) in [
        ("record", 0, 1, 60, false),
        ("prove", 1, 1, 60, false),
        ("prove", 0, 1, 60, true),
        ("prove", 0, 61, 1, false),
    ] {
        let call = Invocation { kind, refused, ran, caller: "cjin", reason: "", picked: 62, answered, seconds: 0 };
        db.save_invocation(&call).unwrap();
        assert_eq!(db.continuing_proof().unwrap(), more);
    }
}

#[test]
fn continuing_proof_orders_same_start_by_pid_not_save_order() {
    use cjin_store::{CallKind, CallStart, History, Invocation};
    use std::time::{SystemTime, UNIX_EPOCH};

    let dir = tempfile::tempdir().unwrap();
    let y = open_store(dir.path(), "batch", "batch", OpenMode::Write).unwrap();
    let x = open_store(dir.path(), "batch", "batch", OpenMode::Write).unwrap();
    let started_ms = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    for (db, pid, picked) in [(&y, 7, 2), (&x, 5, 0)] {
        db.start_call(&CallStart { pid, started_ms, folder: dir.path().into(), commit: None, kind: CallKind::Prove }).unwrap();
        db.save_invocation(&Invocation {
            caller: "cjin", kind: "prove", reason: "", picked, answered: 0, ran: 0, refused: 0, seconds: 0,
        }).unwrap();
        db.close_call(None).unwrap();
    }
    assert!(x.continuing_proof().unwrap());
}

#[test]
fn the_newest_registration_is_the_one_saved_last_even_within_one_millisecond() {
    use cjin_store::{Newest, Observations, RegistrationIndex, SavedRun};
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "sequence", "sequence", OpenMode::Write).unwrap();
    let test = "p:quick";
    for round in 0..20 {
        for key in ["older", "newer"] {
            let run = SavedRun { test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "pass", output: "", caller: "t", group: None, reason: None };
            db.save_run(&run).unwrap();
            let regs = db.registrations_of(&[test.to_string()]).unwrap();
            let Newest::Usable(latest) = &regs.latest_key[test] else {
                panic!("round {round}: newest registration is unusable");
            };
            assert_eq!(latest, key, "round {round}: two saves in one millisecond tied");
        }
    }
}
