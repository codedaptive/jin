// codechi:test zit
use super::recorded_first_commit;
use super::super::open_at::open_at;
use crate::{open_store, store_path};
use ccsrv_db::{Db, OpenMode, persistence_kit::{Column, StoragePredicate, TypedValue}};
use cjin_store::FirstCommit;

#[test]
fn recorded_first_commit_reports_the_stored_identity() {
    let mut failed = Vec::new();
    for (label, cell, expected) in [
        ("no row", None, FirstCommit::None),
        ("text", Some(TypedValue::Text("c3".into())), FirstCommit::Id("c3".into())),
        ("blob", Some(TypedValue::Blob(vec![0xff])), FirstCommit::Unreadable("its first commit cannot be read".into())),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
            let db = open_at(&store_path(dir.path(), "proof"), OpenMode::Write).unwrap();
            db.write(|store| {
                store.delete("store_identity", &StoragePredicate::Eq(Column::new("store_identity", "slot"), TypedValue::Int(0))).map_err(Db::kit)?;
                if let Some(value) = cell {
                    store.upsert("store_identity", [("slot".into(), TypedValue::Int(0)), ("first_commit".into(), value)].into(), &["slot".into()]).map_err(Db::kit)?;
                }
                Ok(())
            }).unwrap();
            assert_eq!(db.read(recorded_first_commit).unwrap(), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
