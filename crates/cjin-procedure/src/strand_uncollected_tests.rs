// codechi:test zut
use crate::strand_uncollected::strand_uncollected;
use cjin_cases::RunnerConfig;
use cjin_discovery::{MissingStore, UncollectedFile};
use cjin_rows::{Row, ABSENT, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn strand_uncollected_rows() {
    let line = "py:a/t.py::test_x tests src.py, which no longer exists. Delete the test or point it at the new file.";
    let mut failed_rows = Vec::new();
    let direct = ("py:a/t.py::test_x", "a/t.py");
    let nested = ("py:a/sub/t.py::test_x", "a/sub/t.py");
    for (name, roots, kept, source, path, (test, file), expected) in [
        ("file listed alone, root listing kept", vec!["a"], "py:a", "py:a/t.py", "a/t.py", direct, vec![line]),
        ("nested root", vec!["a", "a/sub"], "py:a", "py:a/sub/t.py", "a/sub/t.py", nested, vec![]),
        (
            "root listing reports a file under a kept folder listing", vec!["a"], "py:a/sub", "py:a", "a/sub/t.py", nested,
            vec!["py:a/sub/t.py::test_x tests src.py, which no longer exists. Delete the test or point it at the new file."],
        ),
        ("root listing reports a file in a nested root", vec!["a", "a/sub"], "py:a", "py:a", "a/sub/t.py", nested, vec![]),
        ("top root", vec![""], "py:.", "py:a/t.py", "a/t.py", direct, vec![line]),
        ("no root holds it", vec!["b"], "py:a/t.py", "py:a/t.py", "a/t.py", direct, vec![line]),
        ("other file's test is not named", vec!["a"], "py:a", "py:a", "a/other.py", direct, vec![]),
    ] {
        let db = Memory::default();
        let rows = [Row::new(WT, "src.py", "old")];
        db.save_inventory_needing(kept, "k", &rows, &[test.into()], &[], None, &[(test.into(), file.into())]).unwrap();
        db.save_run(&SavedRun {
            test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
            output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let runners = [RunnerConfig {
            name: "py".into(), kind: "pytest".into(), roots: roots.into_iter().map(Into::into).collect(), program: None,
        }];
        let mut files = [UncollectedFile {
            source: source.into(), root: source[3..].into(), tool: "pytest".into(), path: path.into(),
            output: String::new(), stranded: Vec::new(),
        }];
        strand_uncollected(&runners, &|_| ABSENT.into(), &MissingStore::new(&db), &mut files);
        if files[0].stranded != expected {
            failed_rows.push(format!("{name}: expected {expected:?}, got {:?}", files[0].stranded));
        }
    }
    assert!(failed_rows.is_empty(), "{}", failed_rows.join("\n"));
}

#[test]
fn strand_uncollected_distinct_file_chains() {
    let db = Memory::default();
    let rows = [Row::new(WT, "src.py", "old")];
    let test = "py:a/sub/t.py::test_x";
    db.save_inventory_needing("py:a/sub", "k", &rows, &[test.into()], &[], None,
        &[(test.into(), "a/sub/t.py".into())]).unwrap();
    db.save_run(&SavedRun {
        test, key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None,
    }];
    let mut files = [
        UncollectedFile {
            source: "py:a/t.py".into(), root: "a/t.py".into(), tool: "pytest".into(), path: "a/t.py".into(),
            output: String::new(), stranded: Vec::new(),
        },
        UncollectedFile {
            source: "py:a/sub/t.py".into(), root: "a/sub/t.py".into(), tool: "pytest".into(), path: "a/sub/t.py".into(),
            output: String::new(), stranded: Vec::new(),
        },
    ];
    strand_uncollected(&runners, &|_| ABSENT.into(), &MissingStore::new(&db), &mut files);
    assert!(files[0].stranded.is_empty());
    assert_eq!(files[1].stranded, [
        "py:a/sub/t.py::test_x tests src.py, which no longer exists. Delete the test or point it at the new file."
    ]);
}
