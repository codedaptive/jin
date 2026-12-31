// codechi:test zut
use super::super::predicates::{eq, values};
use crate::opening::open_store::open_store;
use ccsrv_db::{persistence_kit::{StorageRow, TypedValue}, OpenMode};
use cjin_store::{Newest, Observations, RegistrationIndex, SavedRun};

fn input_row(key: &str, name: &str, damaged: Option<&str>) -> StorageRow {
    let mut columns = values(&[("key", key), ("kind", "file"), ("name", name), ("hash", "h")], &[]);
    if let Some(column) = damaged {
        columns.insert(column.into(), TypedValue::Blob(vec![0xff]));
    }
    StorageRow::new(columns)
}

#[test]
fn a_damaged_input_row_drops_its_whole_key_and_is_named() {
    let rows = [input_row("damaged", "first", None), input_row("damaged", "second", Some("name")), input_row("intact", "third", None)];
    let (found, broken, damage) = super::direct_rows("t", &rows);
    assert_eq!(found.keys().collect::<Vec<_>>(), ["intact"]);
    assert_eq!(broken.iter().collect::<Vec<_>>(), ["damaged"]);
    assert_eq!(damage.len(), 1);
    assert_eq!(damage[0].unread.name, "t");
    assert_eq!(damage[0].unread.reason, "its name cannot be read");
}

#[test]
fn an_input_row_with_an_unreadable_key_leaves_no_set_complete() {
    let rows = [input_row("intact", "first", None), input_row("other", "second", Some("key"))];
    let (found, _, damage) = super::direct_rows("t", &rows);
    assert!(found.is_empty(), "a set that may lack a row can still answer: {found:?}");
    assert_eq!(damage.len(), 1);
    assert_eq!(damage[0].unread.reason, "its key cannot be read");
}

#[test]
fn a_tie_between_registrations_from_before_the_upgrade_answers_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "tie", "tie", OpenMode::Write).unwrap();
    let test = "p:old";
    for key in ["first", "second"] {
        let run = SavedRun { test, key, rows: &[], duration_ms: Some(1), platform: "p", outcome: "pass", output: "", caller: "t", group: None, reason: None };
        db.save_run(&run, &[]).unwrap();
    }
    db.0.write(|store| {
        store.update("observations", values(&[], &[("time", 1_700_000_000_000)]), &eq("observations", "test", test))
            .map_err(ccsrv_db::Db::kit)?;
        Ok(())
    }).unwrap();
    assert_eq!(db.latest_keys(&[test.to_string()]).unwrap().get(test), None);
    let found = db.registrations_of(&[test.to_string()]).unwrap();
    assert_eq!(found.duration_ms.get(test), None);
    assert_eq!(found.latest_key.get(test), None, "a tie was read as a newest registration");
    assert!(!found.by_test.contains_key(test), "a tied registration can still answer: {:?}", found.by_test);
    let run = SavedRun { test, key: "third", rows: &[], duration_ms: Some(1), platform: "p", outcome: "pass", output: "", caller: "t", group: None, reason: None };
    db.save_run(&run, &[]).unwrap();
    assert_eq!(db.registrations_of(&[test.to_string()]).unwrap().latest_key[test], Newest::Usable("third".into()));
    assert_eq!(db.latest_keys(&[test.to_string()]).unwrap()[test], Newest::Usable("third".into()));
}
