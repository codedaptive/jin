// codechi:test zut
use crate::{stranded_lines, MissingStore};
use cjin_cases::RunnerConfig;
use cjin_rows::{Row, ABSENT, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn stranded_lines_rows() {
    let test = "py:a/sub/t.py::test_x";
    let once = vec![(
        "py:a/sub/t.py::test_x".to_string(),
        "py:a/sub/t.py::test_x tests src.py, which no longer exists. Delete the test or point it at the new file.".to_string(),
    )];
    let mut failed_rows = Vec::new();
    for (name, roots, kept, path, expected) in [
        ("per-file", vec!["a"], vec!["py:a"], "a/sub/t.py", once.clone()),
        ("per-folder", vec!["a"], vec!["py:a"], "a/sub", once.clone()),
        ("intermediate folder", vec!["a"], vec!["py:a/sub"], "a/sub/t.py", once.clone()),
        ("file listing", vec!["a"], vec!["py:a/sub/t.py"], "a/sub/t.py", once.clone()),
        ("nested root", vec!["a", "a/sub"], vec!["py:a"], "a/sub/t.py", vec![]),
        ("configured nested root", vec!["a", "a/sub"], vec!["py:a/sub"], "a/sub/t.py", once.clone()),
        ("other root", vec!["a", "b"], vec!["py:b"], "a/sub/t.py", vec![]),
        ("overlapping listings", vec!["a"], vec!["py:a", "py:a/sub/t.py"], "a/sub/t.py", once.clone()),
        ("old top key", vec![""], vec!["py:"], "a/sub/t.py", vec![]),
        ("written top key", vec![""], vec!["py:."], "a/sub/t.py", once.clone()),
        ("no configured root holds path", vec!["b"], vec!["py:a/sub/t.py"], "a/sub/t.py", once.clone()),
        ("another file", vec!["a"], vec!["py:a"], "a/sub/other.py", once),
    ] {
        let configured = RunnerConfig {
            name: "py".into(), kind: "pytest".into(), roots: roots.into_iter().map(Into::into).collect(), program: None,
        };
        let db = Memory::default();
        let rows = [Row::new(WT, "src.py", "old")];
        for source in kept {
            db.save_inventory_needing(source, "inventory", &rows, &[test.into()], &[], None,
                &[(test.into(), "a/sub/t.py".into())]).unwrap();
        }
        db.save_run(&SavedRun {
            test, key: "stored", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
            output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let actual = stranded_lines(&|_| ABSENT.into(), &MissingStore::new(&db), &configured, path);
        if actual != expected {
            failed_rows.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed_rows.is_empty(), "{}", failed_rows.join("\n"));
}
