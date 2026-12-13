use ccsrv_db::{persistence_kit::SchemaDeclaration, Db, OpenMode};
use cjin_store_db::{open_store, store_path};

#[test]
fn existing_version_reopens_read_only() {
    let dir = tempfile::tempdir().unwrap();
    let id = "proof";
    std::env::set_var("CJIN_STATE_DIR", dir.path());
    let path = store_path(id).unwrap();
    assert_eq!(path, dir.path().join("proof.db"));
    assert!(open_store(id, OpenMode::ReadOnly).is_err());
    assert!(!path.exists());
    drop(open_store(id, OpenMode::Write).unwrap());
    assert!(path.exists());
    open_store(id, OpenMode::ReadOnly).unwrap();
}
#[test]
fn future_jin_schema_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let id = "future";
    std::env::set_var("CJIN_STATE_DIR", dir.path());
    let schema = SchemaDeclaration::new("ccjin", 2, vec![]);
    drop(Db::open(&store_path(id).unwrap(), &schema, OpenMode::Write).unwrap());
    for mode in [OpenMode::Write, OpenMode::ReadOnly] {
        let message = open_store(id, mode).err().expect("future schema");
        assert!(message.contains("newer"), "{message}");
    }
}

#[test]
fn only_an_unfinished_proof_announces_a_continuation() {
    use cjin_store::{History, Invocation};
    let dir = tempfile::tempdir().unwrap();
    std::env::set_var("CJIN_STATE_DIR", dir.path());
    let db = open_store("batch", OpenMode::Write).unwrap();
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
