// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::{clearing, Newest, Observations, Recorded, RegistrationIndex, UNREADABLE_INPUTS, UNREADABLE_KEY};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
mod support;
use store_memory::Damage;
use support::{both, damaged, read, run};

#[test]
fn clearing_reads_both_stores_oldest_first() {
    both(|store| {
        let first = store.save_run(&run("k", "pass", &[])).unwrap();
        let second = store.save_run(&run("k", "error", &[])).unwrap();
        let seen = store.observations_of(&["a".into()]).unwrap();
        let rows = clearing(&seen[&("a".into(), "k".into())], false, |id| store.output_for(id)).unwrap();
        assert_eq!(rows.iter().map(|r| &r.id).collect::<Vec<_>>(), [&first, &second]);
    });
}

#[test]
fn clearing_keeps_readable_history_under_damage() {
    for (case, statement) in [
        ("decode", "UPDATE observations SET outcome=X'ff' WHERE id=?1"),
        ("output", "UPDATE outputs SET text=X'ff' WHERE id=?1"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let first = db.save_run(&run("k", "pass", &[])).unwrap();
        let second = db.save_run(&run("k", "error", &[])).unwrap();
        let bad = db.save_run(&run("k", "error", &[])).unwrap();
        for (id, time) in [(&first, 10), (&second, 20), (&bad, 30)] {
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1);
        }
        assert_eq!(sql.execute(statement, [&bad]).unwrap(), 1);
        let seen = db.observations_of(&["a".into()]).unwrap();
        let rows = clearing(&seen[&("a".into(), "k".into())], false, |id| db.output_for(id)).unwrap();
        assert_eq!(rows.iter().map(|r| &r.id).collect::<Vec<_>>(), [&first, &second], "{case}");
        assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 2, "{case}");
    }
}

#[test]
fn a_key_made_missing_by_a_newer_keyless_record_is_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let first = db.save_run(&run("k", "error", &[])).unwrap();
    let second = db.save_run(&run("other", "pass", &[])).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&first]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=20, key=X'ff' WHERE id=?1", [&second]).unwrap(), 1);
    let tests = ["a".into()];
    let key = ("a".into(), "k".into());
    let seen = db.observations_of(&tests).unwrap();
    let regs = db.registrations_of(&tests).unwrap();
    assert_eq!(regs.missing["a"]["k"], UNREADABLE_KEY);
    assert!(!regs.unreadable_inputs.contains_key("a"));
    let rows = clearing(&seen[&key], false, |id| db.output_for(id)).unwrap();
    assert_eq!(rows.iter().map(|r| &r.id).collect::<Vec<_>>(), [&first]);
    assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 1);
    for (id, expected) in [(&first, 1), (&second, 0)] {
        let flag: i64 = sql.query_row("SELECT forgotten FROM observations WHERE id=?1", [id], |row| row.get(0)).unwrap();
        assert_eq!(flag, expected, "{id}");
    }
    let after = db.observations_of(&tests).unwrap();
    let unread: Vec<_> = after[&("a".into(), String::new())].iter().filter_map(|record| match record {
        Recorded::Damaged(damaged) => Some((damaged.id.clone(), damaged.reason.clone())),
        Recorded::Read(_) => None,
    }).collect();
    assert_eq!(unread, [(second, UNREADABLE_KEY.into())]);
}

#[test]
fn keyless_records_are_named_even_below_every_cutoff() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let save = |key: &str, time: i64, damage: &str| {
        let id = db.save_run(&run(key, "pass", &[])).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1);
        assert_eq!(sql.execute(damage, [&id]).unwrap(), 1);
        id
    };
    let keyless = "UPDATE observations SET key=X'ff' WHERE id=?1";
    let old = save("old", 10, keyless);
    let own = save("k", 20, "UPDATE observations SET outcome='bogus' WHERE id=?1");
    let middle = save("middle", 30, keyless);
    let newest = save("new", 40, keyless);
    let intact = db.save_run(&run("intact", "pass", &[])).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=50 WHERE id=?1", [&intact]).unwrap(), 1);
    let seen = db.observations_of(&["a".into()]).unwrap();
    assert_eq!(read(&seen[&("a".into(), "intact".into())])[0].id, intact);
    let unread: Vec<_> = seen[&("a".into(), "k".into())].iter().filter_map(|record| match record {
        Recorded::Damaged(damaged) => Some((damaged.id.clone(), damaged.reason.clone())),
        Recorded::Read(_) => None,
    }).collect();
    assert_eq!(unread, [
        (own, "unknown outcome".into()), (middle, "unreadable key".into()), (newest, "unreadable key".into()),
    ]);
    assert!(!seen.contains_key(&("a".into(), String::new())));
    assert_eq!(db.registrations_of(&["a".into()]).unwrap().unread["a"], [(old, "unreadable key".into())]);
}

#[test]
fn clearing_leaves_records_with_missing_inputs() {
    damaged("missing inputs", OpenMode::Write, |store| {
        store.save_run(&run("k", "error", &[cjin_rows::Row::new(cjin_rows::WT, "a", "1")])).unwrap();
        store.save_run(&run("k2", "error", &[])).unwrap();
    }, &[Damage::SetGone { test: "a".into(), key: "k".into() }], |store| {
        let tests = ["a".into()];
        let regs = store.registrations_of(&tests).unwrap();
        assert_eq!(regs.missing["a"]["k"], UNREADABLE_INPUTS);
        let lost = regs.unreadable_inputs.get("a").is_some_and(|keys| keys.contains("k"));
        assert!(lost);
        let seen = store.observations_of(&tests).unwrap();
        let key = ("a".into(), "k".into());
        let [Recorded::Damaged(record)] = &seen[&key][..] else { panic!("k") };
        assert_eq!(record.reason, UNREADABLE_INPUTS);
        assert!(clearing(&seen[&key], lost, |id| store.output_for(id)).unwrap().is_empty());
        assert_eq!(store.forget_test("a", &["k".into(), "k2".into()], None).unwrap(), 1);
        assert_eq!(store.observations_of(&tests).unwrap()[&key], seen[&key]);
    });
}

#[test]
fn a_key_cut_off_by_a_newer_keys_unreadable_inputs_is_cleared() {
    damaged("newer inputs gone", OpenMode::Write, |store| {
        store.save_run(&run("k", "error", &[])).unwrap();
        store.save_run(&run("k2", "error", &[cjin_rows::Row::new(cjin_rows::WT, "a", "1")])).unwrap();
    }, &[Damage::SetGone { test: "a".into(), key: "k2".into() }], |store| {
        let tests = ["a".into()];
        let regs = store.registrations_of(&tests).unwrap();
        assert_eq!(regs.missing["a"]["k"], UNREADABLE_INPUTS);
        assert_eq!(regs.missing["a"]["k2"], UNREADABLE_INPUTS);
        assert_eq!(regs.unreadable_inputs["a"], std::collections::BTreeSet::from(["k2".into()]));
        assert_eq!(store.latest_keys(&tests).unwrap()["a"], Newest::Unusable("k2".into()));
        let seen = store.observations_of(&tests).unwrap();
        let key = ("a".into(), "k".into());
        let rows = clearing(&seen[&key], false, |id| store.output_for(id)).unwrap();
        assert_eq!(rows, [read(&seen[&key])[0]]);
        assert_eq!(store.forget_test("a", &["k".into(), "k2".into()], None).unwrap(), 1);
        let after = store.observations_of(&tests).unwrap();
        assert!(!after.contains_key(&key));
        let [Recorded::Damaged(record)] = &after[&("a".into(), "k2".into())][..] else { panic!("k2") };
        assert_eq!(record.reason, UNREADABLE_INPUTS);
    });
}
