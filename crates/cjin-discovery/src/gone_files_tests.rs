// codechi:test zut
use crate::gone_files::gone_files;
use cjin_rows::{Row, ABSENT, LIST, STAT, UNREADABLE, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn gone_files_rows() {
    let db = Memory::default();
    let rows = [Row::new(WT, "p/a.py", "old")];
    db.save_inventory_needing("r:p", "k", &rows, &["r:t".into()], &[], None).unwrap();
    db.save_run(&SavedRun {
        test: "r:t", key: "k", rows: &rows, duration_ms: 1, platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }).unwrap();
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
        let actual = gone_files(&|row| if row.kind == STAT && row.name == "p/a.py" { hash.into() } else { "blob".into() }, &db, &stored);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    let line = "r:t tests a/src.py, which no longer exists. Delete the test or point it at the new file.";
    for (folder, expected) in [("a", vec![("r:t", line)]), (".", vec![("r:t", line)]), ("b", vec![])] {
        let db = Memory::default();
        db.save_inventory_needing("r:a", "k", &[Row::new(WT, "a/src.py", "old")], &["r:t".into()], &[], None).unwrap();
        db.save_run(&SavedRun {
            test: "r:t", key: "k", rows: &[Row::new(LIST, folder, "names")], duration_ms: 1, platform: "p",
            outcome: "pass", output: "", caller: "test", group: None, reason: None,
        }).unwrap();
        let actual = gone_files(&|_| ABSENT.into(), &db, &db.inventories_of("r:a").unwrap());
        if !actual.iter().map(|(test, text)| (test.as_str(), text.as_str())).eq(expected) {
            failures.push(format!("LIST {folder}: got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
