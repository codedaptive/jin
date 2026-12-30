// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::{History, Holder, Live, Observations, Prune, SavedRun, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
mod support;
use support::{prune, run};

#[test]
fn prune_all_matches_live_folder_spelling_exactly() {
    for (held, live, retained) in [
        ("/work/r", "/work/r", true),
        (r"C:\work\r", r"C:\work\r", true),
        ("C:/work/r", r"C:\work\r", false),
        ("C:/work/r", r"\\?\C:\work\r", false),
    ] {
        support::both(|store| {
            let id = store.save_run(&run("held", "pass", &[]), &[]).unwrap();
            store.start_call(&support::start(7, 70, held)).unwrap();
            store.hold_answered(std::slice::from_ref(&id), &[], &[]).unwrap();
            store.close_call(Some(&Holder { folder: held.into(), commit: None, results: vec![id.clone()], receipts: vec![], listings: vec![] })).unwrap();
            for key in ["a", "b", "c", "d", "e", "f", "g"] {
                store.save_run(&run(key, "pass", &[]), &[]).unwrap();
            }
            assert!(store.observation_of(&id).unwrap().is_some(), "held={held:?}, live={live:?}");
            store.prune_all(&Prune { live: Some(Live { folders: vec![live.into()], commits: vec![] }), ..prune() }).unwrap();
            assert_eq!(store.observation_of(&id).unwrap().is_some(), retained, "held={held:?}, live={live:?}");
        });
    }
}

#[test]
fn prune_all_removes_only_expired_serials_with_unreadable_ids() {
    for (case, damage_old, damage_new, text_empty_database_only) in [
        ("removed unreadable id", true, false, false),
        ("kept unreadable id", false, true, false),
        ("two unreadable ids", true, true, false),
        ("removed blob beside kept empty text id, database only", true, false, true),
    ] {
        support::both_with_id_damage(|store, damage, tick, sql| {
            if text_empty_database_only && sql.is_none() { return; }
            let mut ids = Vec::new();
            for key in ["a", "b", "c"] {
                ids.push(store.save_run(&run(key, "pass", &[]), &[]).unwrap());
                tick();
            }
            if damage_old { damage(&ids[0]); }
            if damage_new { damage(&ids[2]); }
            if text_empty_database_only {
                assert_eq!(sql.unwrap().execute("UPDATE observations SET id='' WHERE id=?1", [&ids[2]]).unwrap(), 1, "{case}");
            }
            store.prune_all(&prune()).unwrap();
            if let Some(sql) = sql {
                let count: i64 = sql.query_row("SELECT count(*) FROM observations", [], |row| row.get(0)).unwrap();
                assert_eq!(count, 2, "{case}");
                if damage_old {
                    let count: i64 = sql.query_row("SELECT count(*) FROM observations WHERE id=?1", [ids[0].as_bytes()], |row| row.get(0)).unwrap();
                    assert_eq!(count, 0, "{case}");
                }
                if damage_new {
                    let count: i64 = sql.query_row("SELECT count(*) FROM observations WHERE id=?1", [ids[2].as_bytes()], |row| row.get(0)).unwrap();
                    assert_eq!(count, 1, "{case}");
                }
                if text_empty_database_only {
                    let count: i64 = sql.query_row("SELECT count(*) FROM observations WHERE id='' AND typeof(id)='text'", [], |row| row.get(0)).unwrap();
                    assert_eq!(count, 1, "{case}");
                }
            }
            let history = store.observations_of(&["a".into()]).unwrap();
            assert!(!history.contains_key(&("a".into(), "a".into())), "{case}");
            assert_eq!(history.get(&("a".into(), "b".into())).map(Vec::len), Some(1), "{case}");
            assert_eq!(history.get(&("a".into(), "c".into())).map(Vec::len), Some(1), "{case}");
        });
    }
}

#[test]
fn prune_all_keeps_outputs_for_a_held_unreadable_id_and_a_normal_memory_record() {
    support::both_with_id_damage(|store, damage, tick, sql| {
        let older = store.save_run(&SavedRun { output: "old", ..run("k", "pass", &[]) }, &[]).unwrap();
        tick();
        let newer = store.save_run(&SavedRun { output: "x", ..run("k", "pass", &[]) }, &[]).unwrap();
        damage(&older);
        let readable = if let Some(sql) = sql {
            assert_eq!(sql.execute("UPDATE observations SET id='' WHERE id=?1", [&newer]).unwrap(), 1);
            assert_eq!(sql.execute("UPDATE outputs SET id='' WHERE id=?1", [&newer]).unwrap(), 1);
            ""
        } else {
            newer.as_str()
        };
        store.start_call(&support::start(7, 70, "/work/live")).unwrap();
        store.hold_answered(&[String::new()], &[], &[]).unwrap();
        store.close_call(Some(&Holder { folder: "/work/live".into(), commit: None, results: vec![String::new()], receipts: vec![], listings: vec![] })).unwrap();
        store.prune_all(&Prune { live: Some(Live { folders: vec!["/work/live".into()], commits: vec![] }), ..prune() }).unwrap();
        assert_eq!(store.output_for(readable).unwrap().as_deref(), Some("x"));
        if let Some(sql) = sql {
            let output: String = sql.query_row("SELECT text FROM outputs WHERE serial=(SELECT serial FROM observations WHERE id=?1)", [older.as_bytes()], |row| row.get(0)).unwrap();
            assert_eq!(output, "old");
        } else {
            assert_eq!(store.output_for("").unwrap().as_deref(), Some("old"));
        }
    });
}

#[test]
fn prune_all_keeps_damage_while_it_hides_a_held_result() {
    support::both_with_damage(|store, damage, tick| {
        let older = store.save_run(&run("k", "pass", &[]), &[]).unwrap();
        store.start_call(&support::start(7, 70, "/work/live")).unwrap();
        store.hold_answered(std::slice::from_ref(&older), &[], &[]).unwrap();
        store.close_call(Some(&Holder { folder: "/work/live".into(), commit: None, results: vec![older.clone()], receipts: vec![], listings: vec![] })).unwrap();
        tick();
        let old = [("compiler".into(), "old".into())];
        let bad = store.save_runs_made_with(&[run("k", "pass", &[])], "cargo", "root", &old, &[]).unwrap().remove(0);
        damage(&bad);
        tick();
        store.save_run(&run("b", "pass", &[]), &[]).unwrap();
        tick();
        store.save_run(&run("c", "pass", &[]), &[]).unwrap();
        tick();
        let new = [("compiler".into(), "new".into())];
        let policy = Prune { versions: vec![(("cargo".into(), "root".into()), new.to_vec())], live: Some(Live { folders: vec!["/work/live".into()], commits: vec![] }) };
        store.prune_all(&policy).unwrap();
        let history = store.observations_of(&["a".into()]).unwrap();
        let rows = &history[&(String::from("a"), String::from("k"))];
        assert!(matches!(&rows[..], [cjin_store::Recorded::Read(a), cjin_store::Recorded::Damaged(b)] if a.id == older && b.id == bad));
        tick();
        let newer = store.save_runs_made_with(&[run("k", "pass", &[])], "cargo", "root", &new, &[]).unwrap().remove(0);
        store.prune_all(&policy).unwrap();
        let history = store.observations_of(&["a".into()]).unwrap();
        let rows = &history[&(String::from("a"), String::from("k"))];
        assert!(matches!(&rows[..], [cjin_store::Recorded::Read(a), cjin_store::Recorded::Read(b)] if a.id == older && b.id == newer));
    });
}

#[test]
fn prune_all_ranks_uncleared_results() {
    for (case, runs, target, clear_key, keep_older, expected) in [
        ("cleared newest error leaves failure", [("b", "pass"), ("c", "pass"), ("a", "fail"), ("d", "error")], 2, "d", false, true),
        ("cleared newest error cannot rank its code", [("a", "pass"), ("b", "pass"), ("c", "pass"), ("a", "error")], 0, "a", true, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let memory = Memory::default();
        let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for (name, store, connection) in [
            ("memory", &memory as &dyn Store, None),
            ("database", &database as &dyn Store, Some(&sql)),
        ] {
            let mut ids = Vec::new();
            for (position, (key, outcome)) in runs.into_iter().enumerate() {
                let id = if outcome == "fail" {
                    store.save_runs_made_with(&[run(key, outcome, &[])], "cargo", "root", &[("compiler".into(), "old".into())], &[]).unwrap().remove(0)
                } else {
                    store.save_run(&run(key, outcome, &[]), &[]).unwrap()
                };
                if let Some(connection) = connection {
                    let time = i64::try_from(position + 1).unwrap();
                    assert_eq!(connection.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1);
                    assert_eq!(connection.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1);
                }
                ids.push(id);
            }
            let kept = if keep_older { vec![ids[target].clone()] } else { vec![] };
            store.save_runs_replacing(&[], "", "", &[], &[("a".into(), vec![clear_key.into()])], &kept, &[]).unwrap();
            let new = [("compiler".into(), "new".into())];
            let aux = store.save_runs_made_with(&[SavedRun { test: "aux", ..run("aux", "pass", &[]) }], "cargo", "root", &new, &[]).unwrap();
            support::assert_observation_rows(connection, &ids[3], 1);
            let removed = store.prune_all(&Prune { versions: vec![( ("cargo".into(), "root".into()), new.to_vec())], ..prune() }).unwrap();
            assert_eq!(store.observation_of(&ids[target]).unwrap().is_some(), expected, "{case}: {name}");
            assert_eq!(removed.results, if keep_older { 2 } else { 1 }, "{case}: {name}: cleared");
            support::assert_observation_rows(connection, &ids[3], 0);
            for id in ids[if keep_older { 1 } else { 0 }..3].iter().chain(&aux) {
                assert!(store.observation_of(id).unwrap().is_some(), "{case}: {name}: {id}");
            }
        }
    }
}

#[test]
fn prune_all_cleared_error_does_not_promote_skip_code() {
    let dir = tempfile::tempdir().unwrap();
    let memory = Memory::default();
    let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for (name, store, connection) in [
        ("memory", &memory as &dyn Store, None),
        ("database", &database as &dyn Store, Some(&sql)),
    ] {
        let mut ids = Vec::new();
        for (position, (key, outcome)) in [("a", "pass"), ("b", "pass"), ("c", "pass"), ("d", "skipped"), ("d", "error")].into_iter().enumerate() {
            let id = store.save_run(&run(key, outcome, &[]), &[]).unwrap();
            if let Some(connection) = connection {
                let time = i64::try_from(position + 1).unwrap();
                assert_eq!(connection.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1);
                assert_eq!(connection.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1);
            }
            ids.push(id);
        }
        store.save_runs_replacing(&[], "", "", &[], &[("a".into(), vec!["d".into()])], &[ids[3].clone()], &[]).unwrap();
        assert!(store.observation_of(&ids[3]).unwrap().is_some(), "{name}: skip");
        assert!(store.observation_of(&ids[4]).unwrap().is_none(), "{name}: cleared error");
        store.prune_all(&prune()).unwrap();
        for id in &ids[1..3] {
            assert!(store.observation_of(id).unwrap().is_some(), "{name}: result {id}");
        }
    }
}

#[test]
fn prune_all_keeps_newest_error_without_registration() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let mut ids = Vec::new();
    for (time, (key, outcome)) in [("a", "pass"), ("b", "pass"), ("c", "pass"), ("orphan", "error")].into_iter().enumerate() {
        let id = db.save_run(&run(key, outcome, &[]), &[]).unwrap();
        let time = i64::try_from(time + 1).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1);
        assert_eq!(sql.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1);
        ids.push(id);
    }
    assert_eq!(sql.execute("DELETE FROM registrations WHERE test='a' AND key='orphan'", []).unwrap(), 1);
    db.prune_all(&prune()).unwrap();
    assert!(db.observation_of(&ids[3]).unwrap().is_some());
}

#[test]
fn prune_all_keeps_newest_keyless_error() {
    for (case, forget_keyed, damage, expected_rows) in [
        ("readable results remain", false, "UPDATE observations SET key=X'ff' WHERE id=?1", 1),
        ("no readable results remain", true, "UPDATE observations SET key=X'ff' WHERE id=?1", 1),
        ("keyless result has unreadable time and hides nothing", true, "UPDATE observations SET key=X'ff', time='never' WHERE id=?1", 0),
        ("newest error has dangling versions", true, "UPDATE observations SET versions=999 WHERE id=?1", 1),
        ("newest error has unreadable build", true, "UPDATE observations SET build=X'ff' WHERE id=?1", 1),
        ("unreadable outcome hides nothing", true, "UPDATE observations SET outcome=X'ff' WHERE id=?1", 0),
        ("unreadable time hides nothing", true, "UPDATE observations SET time='never' WHERE id=?1", 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let mut ids = Vec::new();
        for (position, (key, outcome)) in [("a", "pass"), ("b", "pass"), ("x", "error")].into_iter().enumerate() {
            if forget_keyed && key == "x" {
                assert_eq!(db.clear_tests(&["a".into()]).unwrap(), 2, "{case}");
            }
            let id = db.save_run(&run(key, outcome, &[]), &[]).unwrap();
            let time = i64::try_from(position + 1).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1, "{case}");
            assert_eq!(sql.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1, "{case}");
            ids.push(id);
        }
        assert_eq!(sql.execute(damage, [&ids[2]]).unwrap(), 1, "{case}");
        support::assert_observation_rows(Some(&sql), &ids[2], 1);
        db.prune_all(&prune()).unwrap();
        support::assert_observation_rows(Some(&sql), &ids[2], expected_rows);
        if forget_keyed {
            for id in &ids[..2] { support::assert_observation_rows(Some(&sql), id, 0); }
        } else {
            assert!(db.observation_of(&ids[1]).unwrap().is_some(), "{case}");
        }
    }
}

#[test]
fn prune_all_keeps_disputes_and_newest_known_failures_with_unread_records() {
    for (case, first_outcome, last_key, damage, first_time, last_time) in [
        ("unreadable versions form dispute", "pass", "a", "UPDATE observations SET versions=999 WHERE id=?1", 1, 5),
        ("unknown flag does not displace failure", "fail", "x", "UPDATE observations SET forgotten='x' WHERE id=?1", 5, 6),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let mut ids = Vec::new();
        for (position, (key, outcome)) in [("a", first_outcome), ("b", "pass"), ("c", "pass"), ("d", "pass"), (last_key, "error")].into_iter().enumerate() {
            let id = db.save_run(&run(key, outcome, &[]), &[]).unwrap();
            let time = i64::try_from(position + 1).unwrap();
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (&id, time)).unwrap(), 1, "{case}");
            assert_eq!(sql.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1, "{case}");
            ids.push(id);
        }
        assert_eq!(sql.execute("UPDATE registrations SET time=1 WHERE test='a' AND key='a'", []).unwrap(), 1, "{case}");
        for (id, time) in [(&ids[0], first_time), (&ids[4], last_time)] {
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1, "{case}");
        }
        assert_eq!(sql.execute(damage, [&ids[4]]).unwrap(), 1, "{case}");
        for id in [&ids[0], &ids[4]] { support::assert_observation_rows(Some(&sql), id, 1); }
        db.prune_all(&prune()).unwrap();
        for id in [&ids[0], &ids[4]] { support::assert_observation_rows(Some(&sql), id, 1); }
    }
}

#[test]
fn prune_all_retains_unreadable_records_only_while_they_make_kept_results_missing() {
    for (case, damage, retain_older, expected) in [
        ("keyless newer than kept results", "UPDATE observations SET key=X'ff', time=50 WHERE id=?1", false, true),
        ("keyless older than kept results", "UPDATE observations SET key=X'ff', time=0 WHERE id=?1", false, false),
        ("unreadable outcome with held result", "UPDATE observations SET outcome='bogus', time=20 WHERE id=?1", true, true),
        ("unreadable outcome without held result", "UPDATE observations SET outcome='bogus', time=20 WHERE id=?1", false, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let older = db.save_run(&run("a", if case.starts_with("keyless") { "pass" } else { "fail" }, &[]), &[]).unwrap();
        let bad = db.save_run(&run(if case.starts_with("keyless") { "x" } else { "a" }, "pass", &[]), &[]).unwrap();
        let b = db.save_run(&run("b", "pass", &[]), &[]).unwrap();
        let c = db.save_run(&run("c", "pass", &[]), &[]).unwrap();
        for (id, time) in [(&older, 10), (&bad, 20), (&b, 30), (&c, 40)] {
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1);
        }
        for (key, time) in [("a", if case.starts_with("keyless") { 10 } else { 20 }), ("b", 30), ("c", 40)] {
            assert_eq!(sql.execute("UPDATE registrations SET time=?2 WHERE test='a' AND key=?1", (key, time)).unwrap(), 1);
        }
        if retain_older {
            db.start_call(&support::start(7, 70, "/work/live")).unwrap();
            db.hold_answered(std::slice::from_ref(&older), &[], &[]).unwrap();
            db.close_call(Some(&Holder { folder: "/work/live".into(), commit: None, results: vec![older.clone()], receipts: vec![], listings: vec![] })).unwrap();
        }
        if case.starts_with("keyless") {
            assert_eq!(sql.execute("DELETE FROM registrations WHERE test='a' AND key='x'", []).unwrap(), 1);
        }
        assert_eq!(sql.execute(damage, [&bad]).unwrap(), 1);
        db.prune_all(&Prune { live: Some(Live { folders: vec!["/work/live".into()], commits: vec![] }), ..prune() }).unwrap();
        let present: i64 = sql.query_row("SELECT count(*) FROM observations WHERE id=?1", [&bad], |row| row.get(0)).unwrap();
        assert_eq!(present == 1, expected, "{case}");
        if case == "keyless newer than kept results" {
            for id in [&older, &b, &c] {
                sql.execute("DELETE FROM observations WHERE id=?1", [id]).unwrap();
            }
            db.prune_all(&prune()).unwrap();
            let present: i64 = sql.query_row("SELECT count(*) FROM observations WHERE id=?1", [&bad], |row| row.get(0)).unwrap();
            assert_eq!(present, 0, "{case}: no kept result remains");
        }
    }
}
