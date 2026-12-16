// codechi:test zut
use ccsrv_db::{persistence_kit::SchemaDeclaration, Db, OpenMode};
use cjin_store_db::{open_store, store_path};

#[test]
fn existing_version_reopens_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let id = "proof";
    let path = store_path(dir.path(), id);
    assert_eq!(path, dir.path().join("proof.db"));
    assert!(open_store(dir.path(), id, OpenMode::ReadOnly).is_err());
    assert!(!path.exists());
    drop(open_store(dir.path(), id, OpenMode::Write).unwrap());
    assert!(path.exists());
    open_store(dir.path(), id, OpenMode::ReadOnly).unwrap();
}
#[test]
fn future_jin_schema_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let id = "future";
    let schema = SchemaDeclaration::new("ccjin", 8, vec![]);
    drop(Db::open(&store_path(dir.path(), id), &schema, OpenMode::Write).unwrap());
    for mode in [OpenMode::Write, OpenMode::ReadOnly] {
        let message = open_store(dir.path(), id, mode).err().expect("future schema");
        assert!(message.contains("newer"), "{message}");
    }
}

#[test]
fn only_an_unfinished_proof_announces_a_continuation() {
    use cjin_store::{History, Invocation};
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "batch", OpenMode::Write).unwrap();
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
