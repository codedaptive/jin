// codechi:test zut
use crate::gone_files::gone_files;
use crate::MissingStore;
use cjin_rows::{Row, ABSENT, LIST, STAT, UNREADABLE, WT};
use cjin_store::{Deadline, Inventories, Observations, SavedRun};
use std::time::Duration;
use store_memory::Memory;

#[test]
fn gone_files_rows() {
    let db = Memory::default();
    let rows = [Row::new(WT, "p/a.py", "old")];
    db.save_inventory_needing("r:p", "k", &rows, &["r:t".into()], &[], None, &[("r:t".into(), "p/test_t.py".into())]).unwrap();
    db.save_run(&SavedRun {
        test: "r:t", key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    let stored = db.inventories_of("r:p").unwrap();
    let cases = [
        ("absent", ABSENT, vec![("r:t".to_string(),
            "r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.".to_string())]),
        ("unreadable", UNREADABLE, vec![]),
        ("file", "f", vec![]),
        ("directory", "d", vec![]),
    ];
    let mut failures = Vec::new();
    for (name, hash, expected) in cases {
        let actual = gone_files(&|row| if !crate::in_look() { "asked outside the look".into() } else if row.kind == STAT && row.name == "p/a.py" { hash.into() } else { "blob".into() }, &MissingStore::new(&db), &stored);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    let line = "r:t tests a/src.py, which no longer exists. Delete the test or point it at the new file.";
    for (folder, expected) in [("a", vec![("r:t", line)]), (".", vec![("r:t", line)]), ("b", vec![])] {
        let db = Memory::default();
        db.save_inventory_needing("r:a", "k", &[Row::new(WT, "a/src.py", "old")], &["r:t".into()], &[], None,
            &[("r:t".into(), "a/test_t.py".into())]).unwrap();
        db.save_run(&SavedRun {
            test: "r:t", key: "k", rows: &[Row::new(LIST, folder, "names")], duration_ms: Some(1), platform: "p",
            outcome: "pass", output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let actual = gone_files(&|_| ABSENT.into(), &MissingStore::new(&db), &db.inventories_of("r:a").unwrap());
        if !actual.iter().map(|(test, text)| (test.as_str(), text.as_str())).eq(expected) {
            failures.push(format!("LIST {folder}: got {actual:?}"));
        }
    }
    for (folder, expected) in [(".", true), ("other", false)] {
        let db = Memory::default();
        db.save_inventory_needing("r:top", "k", &[Row::new(WT, "src.py", "old")], &["r:t".into()], &[], None,
            &[("r:t".into(), "test_t.py".into())]).unwrap();
        db.save_run(&SavedRun {
            test: "r:t", key: "k", rows: &[Row::new(LIST, folder, "names:old")], duration_ms: Some(1), platform: "p",
            outcome: "pass", output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let actual = gone_files(&|_| ABSENT.into(), &MissingStore::new(&db), &db.inventories_of("r:top").unwrap());
        let wanted = if expected { vec![("r:t".to_string(), "r:t tests src.py, which no longer exists. Delete the test or point it at the new file.".to_string())] } else { vec![] };
        if actual != wanted {
            failures.push(format!("top LIST {folder}: expected {wanted:?}, got {actual:?}"));
        }
    }
    let cases = [
        ("newest code", vec![("r:t", "old", true), ("r:t", "new", false)], false, vec![]),
        ("own root", vec![("r:t", "new", true), ("r:u", "new", true)], false, vec![
            ("r:t", "r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file."),
        ]),
        ("reads unavailable", vec![], true, vec![
            ("r:t", "r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file."),
            ("r:i", "r:i tests p/a.py, which no longer exists. Delete the test or point it at the new file."),
        ]),
    ];
    for (name, runs, unavailable, expected) in cases {
        let healthy = Memory::default();
        let rows = [Row::new(WT, "p/a.py", "old")];
        let ignored = if unavailable { vec!["r:i".into()] } else { vec![] };
        healthy.save_inventory_needing("r:p", "inventory", &rows, &["r:t".into()], &ignored, None,
            &[("r:t".into(), "p/test_t.py".into())]).unwrap();
        for (test, key, reads_file) in runs {
            healthy.save_run(&SavedRun {
                test, key, rows: if reads_file { &rows } else { &[] }, duration_ms: Some(1), platform: "p",
                outcome: "pass", output: "", caller: "test", group: None, reason: None,
            }, &[]).unwrap();
        }
        let stored = healthy.inventories_of("r:p").unwrap();
        let unavailable_db = Memory::default().with_deadline(Deadline::new(Duration::ZERO));
        let db = if unavailable { &unavailable_db } else { &healthy };
        let actual = gone_files(&|_| ABSENT.into(), &MissingStore::new(db), &stored);
        if !actual.iter().map(|(test, line)| (test.as_str(), line.as_str())).eq(expected) {
            failures.push(format!("{name}: got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn gone_files_names_listed_test_with_lost_inputs() {
    let db = Memory::default();
    db.save_inventory_needing("r:p", "inventory", &[Row::new(WT, "p/a.py", "old")], &["r:t".into()], &[], None,
        &[("r:t".into(), "p/test_t.py".into())]).unwrap();
    db.save_run(&SavedRun {
        test: "r:t", key: "new", rows: &[Row::new(WT, "p/b.py", "other")], duration_ms: Some(1), platform: "p",
        outcome: "pass", output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    assert!(db.lose(store_memory::Damage::SetGone { test: "r:t".into(), key: "new".into() }).unwrap());
    let stored = db.inventories_of("r:p").unwrap();
    assert_eq!(gone_files(&|_| ABSENT.into(), &MissingStore::new(&db), &stored), vec![(
        "r:t".to_string(),
        "r:t tests p/a.py, which no longer exists. Delete the test or point it at the new file.".to_string(),
    )]);
}
