// codechi:test zit
use super::settle_pass;
use crate::inputs::{among_ints, CHUNK};
use crate::predicates::{eq, values};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError, OpenMode};
use std::time::Duration;

fn insert_error(store: &dyn RowStore, id: &str, output: Option<&str>) -> Result<(), DbError> {
    store.insert(
        "observations",
        values(
            &[("id", id), ("test", id), ("key", "key"), ("outcome", "error"), ("caller", "test")],
            &[("forgotten", 0), ("time", 0), ("versions", 0)],
        ),
    ).map_err(Db::kit)?;
    if let Some(text) = output {
        store.insert("outputs", values(&[("id", id), ("text", text)], &[])).map_err(Db::kit)?;
    }
    Ok(())
}

#[test]
fn stops_at_its_limit_and_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let db = crate::open_store(dir.path(), "x", OpenMode::Write).unwrap();
    db.0.write(|store| {
        let marker = among_ints("call_ids", "slot", &[2]);
        assert_eq!(store.count("call_ids", Some(&marker)).map_err(Db::kit)?, 1);
        for i in 0..=CHUNK {
            insert_error(store, &format!("{i:04}"), Some("=== 1 skipped in 1s ==="))?;
        }
        store.delete("call_ids", &marker).map_err(Db::kit)?;
        Ok(())
    }).unwrap();

    assert!(!settle_pass(&db.0, Some(Duration::ZERO)).unwrap());
    db.0.read(|store| {
        assert_eq!(store.count("call_ids", Some(&among_ints("call_ids", "slot", &[2]))).map_err(Db::kit)?, 0);
        assert_eq!(store.count("prune_cursor", Some(&among_ints("prune_cursor", "slot", &[2]))).map_err(Db::kit)?, 1);
        assert_eq!(store.count("observations", Some(&eq("observations", "outcome", "skipped"))).map_err(Db::kit)?, 400);
        Ok(())
    }).unwrap();

    assert!(settle_pass(&db.0, None).unwrap());
    db.0.read(|store| {
        assert_eq!(store.count("call_ids", Some(&among_ints("call_ids", "slot", &[2]))).map_err(Db::kit)?, 1);
        assert_eq!(store.count("prune_cursor", Some(&among_ints("prune_cursor", "slot", &[2]))).map_err(Db::kit)?, 0);
        assert_eq!(store.count("observations", Some(&eq("observations", "outcome", "skipped"))).map_err(Db::kit)?, 401);
        Ok(())
    }).unwrap();
}

#[test]
fn leaves_real_and_cut_errors() {
    let dir = tempfile::tempdir().unwrap();
    let db = crate::open_store(dir.path(), "x", OpenMode::Write).unwrap();
    let text = format!("=== 1 skipped in 1s ===\n{}", "x".repeat(70_000));
    let cut = cjin_store::cut_output(&text);
    db.0.write(|store| {
        for (id, output) in [
            ("real", Some("=== 1 failed in 1s ===")),
            ("cut", Some(cut.as_ref())),
            ("missing", None),
        ] {
            insert_error(store, id, output)?;
        }
        store.delete("call_ids", &among_ints("call_ids", "slot", &[2])).map_err(Db::kit)?;
        Ok(())
    }).unwrap();

    assert!(settle_pass(&db.0, None).unwrap());
    db.0.read(|store| {
        for id in ["real", "cut", "missing"] {
            let rows = store.query("observations", Some(&eq("observations", "id", id)), &[], Some(1), None).map_err(Db::kit)?;
            assert_eq!(rows.len(), 1, "{id}");
            assert_eq!(ccsrv_db::text_of(&rows[0], "outcome"), "error", "{id}");
        }
        Ok(())
    }).unwrap();
}
