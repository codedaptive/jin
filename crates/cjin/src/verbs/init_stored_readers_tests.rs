// codechi:test zit
use super::init_stored_readers::init_stored_readers;
use ccsrv_db::OpenMode;
use cjin_rows::{Row, WT};
use cjin_store::SavedRun;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn init_stored_readers_uses_existing_store() {
    let mut failed = Vec::new();
    for (label, paths, expected) in [
        ("empty paths do not open", vec![], vec![]),
        ("open error", vec!["tests/b.rs"], vec![]),
        ("no store", vec!["tests/b.rs"], vec![]),
        ("stored reader", vec!["tests/b.rs"], vec![("tests/b.rs", vec!["reader"])])
    ] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let context = if label == "no store" || label == "stored reader" {
                let (ctx, _) = crate::context::unresolved_tests::git_context(top.path(), state.path(), "named");
                if label == "stored reader" {
                    crate::with_store::with_store(&ctx, OpenMode::Write, &crate::store_call::StoreCall::new(), &mut |db| {
                        db.save_runs(&[SavedRun {
                            test: "reader", key: "key", rows: &[Row::new(WT, "tests/b.rs", "hash")],
                            duration_ms: 1, platform: "test", outcome: "pass", output: "", caller: "test", group: None,
                        }]).map(|_| ())
                    }).unwrap();
                }
                Some(ctx)
            } else { None };
            let context = RefCell::new(context);
            let open = || {
                if label == "empty paths do not open" { panic!("open called for empty paths"); }
                if label == "open error" { return Err("open error".to_string()); }
                Ok(context.borrow_mut().take().unwrap())
            };
            let paths: BTreeSet<String> = paths.into_iter().map(String::from).collect();
            let expected: BTreeMap<String, BTreeSet<String>> = expected.into_iter().map(|(path, ids)| {
                (path.into(), ids.into_iter().map(String::from).collect())
            }).collect();
            assert_eq!(init_stored_readers(&open, &paths), expected, "{label}");
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
