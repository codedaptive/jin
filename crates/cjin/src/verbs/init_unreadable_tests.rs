// codechi:test zit
use super::init_listed::Unplaced;
use super::init_unreadable::init_unreadable;
use ccsrv_db::OpenMode;
use cjin_rows::{Row, WT};
use cjin_runner::RunFault;
use cjin_store::SavedRun;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn init_unreadable_names_held_tests_and_stored_readers() {
    let mut failed = Vec::new();
    for label in ["empty files", "no store", "stored reader", "folder held", "open error", "unreadable store"] {
        let row = std::panic::catch_unwind(|| {
            let top = tempfile::tempdir().unwrap();
            let state = tempfile::tempdir().unwrap();
            let context = if matches!(label, "no store" | "stored reader" | "folder held" | "unreadable store") {
                let (ctx, _) = crate::context::unresolved_tests::git_context(top.path(), state.path());
                if label == "stored reader" {
                    crate::with_store::with_store(&ctx, OpenMode::Write, &crate::store_call::StoreCall::new(), &mut |db, settlement| {
                        assert!(std::ptr::addr_eq(db, settlement));
                        db.save_runs(&[SavedRun {
                            test: "reader_t", key: "key", rows: &[Row::new(WT, "tests/b.rs", "hash")],
                            duration_ms: Some(1), platform: "test", outcome: "pass", reason: None, output: "", caller: "test", group: None,
                        }], &[]).map(|_| ()).map_err(RunFault::from)
                    }).unwrap();
                }
                if label == "unreadable store" {
                    std::fs::write(cjin_store_db::store_path(&ctx.state_folder, ctx.name.as_deref().expect("fixture repository has a commit")), b"not a database").unwrap();
                }
                Some(ctx)
            } else {
                None
            };
            let context = RefCell::new(context);
            let open = || {
                if label == "empty files" { panic!("open called for empty files"); }
                if label == "open error" { return Err(RunFault::Failed("4:boom".into())); }
                Ok(context.borrow_mut().take().unwrap())
            };
            let files: BTreeSet<String> = match label {
                "empty files" => vec![],
                "no store" => vec!["tests/b.rs", "tests/c.rs"],
                "folder held" => vec!["tests/test_a.py"],
                _ => vec!["tests/b.rs"],
            }.into_iter().map(String::from).collect();
            let held = BTreeMap::from([("tests/b.rs".to_string(), BTreeSet::from(["held_b".to_string()]))]);
            let unplaced = match label {
                "stored reader" => Unplaced::from([("tests/".to_string(), vec![("unplaced_b".to_string(), Some("tests/b.rs".to_string()))])]),
                "folder held" => Unplaced::from([(
                    "tests/".to_string(),
                    vec![("r:tests/::folder_held".to_string(), Some("tests/test_a.py".to_string()))],
                )]),
                _ => Unplaced::new(),
            };
            let result = init_unreadable(&open, &files, &held, &unplaced);
            match label {
                "empty files" => assert_eq!(result, Ok(BTreeMap::new()), "{label}"),
                "no store" => assert_eq!(result, Ok(BTreeMap::from([
                    ("tests/b.rs".to_string(), BTreeSet::from(["held_b".to_string()])),
                    ("tests/c.rs".to_string(), BTreeSet::new()),
                ])), "{label}"),
                "stored reader" => assert_eq!(result, Ok(BTreeMap::from([(
                    "tests/b.rs".to_string(),
                    BTreeSet::from(["held_b".to_string(), "reader_t".to_string(), "unplaced_b".to_string()]),
                )])), "{label}"),
                "folder held" => assert_eq!(result, Ok(BTreeMap::from([(
                    "tests/test_a.py".to_string(),
                    BTreeSet::from(["r:tests/::folder_held".to_string()]),
                )])), "{label}"),
                "open error" => assert_eq!(result, Err(RunFault::Failed("4:boom".into())), "{label}"),
                "unreadable store" => {
                    let e = result.unwrap_err();
                    assert_eq!(cjin_cases::ToolFault::from_text(e.message()).unwrap().reason, "store-not-ready", "{label}: {e:?}");
                }
                _ => unreachable!(),
            }
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
