// codechi:test zit
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{Newest, Observations, RegistrationIndex};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap};
use support::run;

#[test]
fn damage_to_a_shared_input_makes_every_record_reading_it_missing_in_database() {
    let mut failed = Vec::new();
    for (case, new_rows, shared_set) in [
        ("shared row", vec![Row::new(WT, "f", "f"), Row::new(WT, "g", "g")], false),
        ("shared set", vec![Row::new(WT, "f", "f")], true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_run(&run("old", "pass", &[Row::new(WT, "f", "f")])).unwrap();
            db.save_run(&run("new", "pass", &new_rows)).unwrap();
            drop(db);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            if shared_set {
                assert!(sql.query_row("SELECT (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='old') = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')", [], |row| row.get::<_, bool>(0)).unwrap(), "{case}: shared digest");
                assert_eq!(sql.execute("DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner='a' AND key='new')", []).unwrap(), 1, "{case}: delete shared set");
            } else {
                let count: i64 = sql.query_row("SELECT count(*) FROM input_rows WHERE name='f'", [], |row| row.get(0)).unwrap();
                assert_eq!(count, 1, "{case}: shared row count");
                assert_eq!(sql.execute("DELETE FROM input_rows WHERE name='f'", []).unwrap(), 1, "{case}: delete shared row");
            }
            drop(sql);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            let expected = HashMap::from([("a".into(), Newest::Unusable("new".into()))]);
            assert_eq!(db.latest_keys(&["a".into()]).unwrap(), expected, "{case}: latest keys");
            let registrations = db.registrations_of(&["a".into()]).unwrap();
            assert_eq!(registrations.latest_key, expected, "{case}: registrations latest key");
            assert!(!registrations.by_test.contains_key("a"), "{case}: usable records");
            assert_eq!(db.unsettled_among(&["".into()]).unwrap(), BTreeSet::from(["a".to_string()]), "{case}: unsettled");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
