// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_rows::{Row, WT};
use cjin_store::{Inventories, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
use support::{both, prune};

#[test]
fn failed_inventory_round_trips() {
    both(|store| {
        let rows = [Row::new(WT, "file", "v1")];
        store.save_failed_inventory("src", "key", &rows, "cargo test --list failed").unwrap();
        let inventories = store.inventories_of("src").unwrap();
        assert_eq!(inventories.len(), 1);
        let inventory = &inventories[0];
        assert_eq!(inventory.key, "key");
        assert_eq!(inventory.rows, rows);
        assert_eq!(inventory.failure.as_deref(), Some("cargo test --list failed"));
        assert!(inventory.tests.is_empty());
        assert!(inventory.ignored.is_empty());
        assert_eq!(inventory.needs_features, None);
    });
}

#[test]
fn listings_replace_each_other_at_the_same_key() {
    let check = |store: &dyn Store, sets_linked: &dyn Fn()| {
        let failed_rows = [Row::new(WT, "file", "failed")];
        let good_rows = [Row::new(WT, "file", "good")];
        store.save_failed_inventory("src", "key", &failed_rows, "boom").unwrap();
        store.save_inventory_needing("src", "key", &good_rows, &["a".into()], &[], None, &[("a".into(), "tests/a.py".into())]).unwrap();
        let inventories = store.inventories_of("src").unwrap();
        assert_eq!(inventories.len(), 1);
        assert_eq!(inventories[0].key, "key");
        assert_eq!(inventories[0].rows, good_rows);
        assert_eq!(inventories[0].tests, ["a"]);
        assert_eq!(inventories[0].test_files, [("a".to_string(), "tests/a.py".to_string())]);
        assert_eq!(inventories[0].failure, None);
        sets_linked();

        store.save_failed_inventory("src", "key", &failed_rows, "boom").unwrap();
        let inventories = store.inventories_of("src").unwrap();
        assert_eq!(inventories.len(), 1);
        assert_eq!(inventories[0].key, "key");
        assert_eq!(inventories[0].rows, failed_rows);
        assert_eq!(inventories[0].failure.as_deref(), Some("boom"));
        assert!(inventories[0].tests.is_empty());
        assert!(inventories[0].test_files.is_empty());
        sets_linked();
    };
    check(&Memory::default(), &|| {});
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", "proof", Write).unwrap(), &|| support::assert_no_unlinked_sets(dir.path()));
}

#[test]
fn good_inventory_has_no_failure() {
    both(|store| {
        store.save_inventory_needing("src", "key", &[], &["a".into()], &["skip".into()], None, &[("a".into(), "tests/a.py".into())]).unwrap();
        let inventories = store.inventories_of("src").unwrap();
        assert_eq!(inventories.len(), 1);
        assert_eq!(inventories[0].key, "key");
        assert_eq!(inventories[0].tests, ["a"]);
        assert_eq!(inventories[0].ignored, ["skip"]);
        assert_eq!(inventories[0].failure, None);
    });
}

#[test]
fn database_reads_and_writes_both_inventory_encodings() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "file", "v")];
    db.save_inventory_needing("src", "good", &rows, &["a".into()], &["skip".into()], None, &[("a".into(), "tests/a.py".into())]).unwrap();
    db.save_failed_inventory("src", "failed", &rows, "boom").unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for (key, encoded) in [
        ("good", "[[\"a\"],[\"skip\"],null]"),
        ("failed", "[[],[],null,\"boom\"]"),
    ] {
        let written: String = sql.query_row(
            "SELECT tests FROM inventory WHERE source=?1 AND key=?2", ["src", key], |row| row.get(0),
        ).unwrap();
        assert_eq!(written, encoded, "{key}");
    }
    let inventories = db.inventories_of("src").unwrap();
    assert_eq!(inventories.len(), 2);
    let failed = inventories.iter().find(|inventory| inventory.key == "failed").unwrap();
    assert_eq!(failed.rows, rows);
    assert_eq!(failed.failure.as_deref(), Some("boom"));
    assert!(failed.tests.is_empty());
    assert!(failed.ignored.is_empty());
    assert_eq!(failed.needs_features, None);
    let good = inventories.iter().find(|inventory| inventory.key == "good").unwrap();
    assert_eq!(good.rows, rows);
    assert_eq!(good.tests, ["a"]);
    assert_eq!(good.ignored, ["skip"]);
    assert_eq!(good.needs_features, None);
    assert_eq!(good.failure, None);
}

fn prune_failed_listing(store: &dyn Store) {
    store.save_failed_inventory("a", "k1", &[Row::new(WT, "file", "k1")], "boom").unwrap();
    for key in ["k2", "k3"] {
        store.save_inventory_needing("a", key, &[Row::new(WT, "file", key)], &[], &[], None, &[]).unwrap();
    }
    store.prune(&prune()).unwrap();
    let mut keys: Vec<_> = store.inventories_of("a").unwrap().into_iter().map(|inventory| inventory.key).collect();
    keys.sort();
    assert_eq!(keys, ["k2", "k3"]);
}

#[test]
fn pruning_drops_failed_listings_and_unlinked_sets() {
    both(prune_failed_listing);
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    prune_failed_listing(&db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count = |query| sql.query_row::<i64, _, _>(query, [], |row| row.get(0)).unwrap();
    assert!(count("SELECT count(*) FROM input_sets") > 0);
    assert_eq!(count("SELECT count(*) FROM input_sets WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
    assert_eq!(count("SELECT count(*) FROM input_members WHERE digest NOT IN (SELECT digest FROM input_links)"), 0);
}
