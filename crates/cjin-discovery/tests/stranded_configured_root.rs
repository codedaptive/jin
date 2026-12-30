use cjin_cases::RunnerConfig;
use cjin_discovery::{discover_picked, MissingStore};
use cjin_rows::{Row, ABSENT, WT};
use cjin_runner::ListingError;
use cjin_store::{Inventories, Observations, SavedRun};
use runner_fake::Fake;
use store_memory::Memory;

#[test]
fn fresh_refusals_use_the_deepest_configured_root() {
    let mut failures = Vec::new();
    for (name, error) in [
        ("pending", ListingError::Pending {
            message: "1:listing failed".into(), tracer_reason: None, tests: vec![],
            stop: None, faults: vec![], unkept: None,
        }),
        ("build", ListingError::Fatal("1:build failed".into())),
    ] {
        let db = Memory::default();
        let test = "py:a/sub/test_x.py::test_x";
        let rows = [Row::new(WT, "a/src.py", "old")];
        db.save_inventory_needing("py:a/sub", "listed", &rows, &[test.into()], &[], None,
            &[(test.into(), "a/sub/test_x.py".into())]).unwrap();
        db.save_run(&SavedRun {
            test, key: "run", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
            output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let outer = "py:a/test_outer.py::test_outer";
        db.save_inventory_needing("py:a", "outer", &rows, &[outer.into()], &[], None,
            &[(outer.into(), "a/test_outer.py".into())]).unwrap();
        db.save_run(&SavedRun {
            test: outer, key: "outer-run", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
            output: "", caller: "test", group: None, reason: None,
        }, &[]).unwrap();
        let walk = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a/sub/test_x.py".into()], program: None }];
        let _configured = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "a/sub".into()], program: None }];
        let runner = Fake { listing_error: Some(error), ..Fake::default() };
        let (_, _, _, refused) = discover_picked(
            &walk, &_configured, &|_| &runner, &|_| {}, &|_| ABSENT.into(), &MissingStore::new(&db), &|_| true,
        ).unwrap();
        let expected = "py:a/sub/test_x.py::test_x tests a/src.py, which no longer exists. Delete the test or point it at the new file.";
        if !refused.fatal.as_deref().is_some_and(|text| text.contains(expected)) {
            failures.push(format!("{name}: expected {expected:?} in {:?}", refused.fatal));
        }
        if refused.fatal.as_deref().is_some_and(|text| text.contains(outer)) {
            failures.push(format!("{name}: included outer root: {:?}", refused.fatal));
        }
        if refused.failed != ["py:a/sub/test_x.py"] {
            failures.push(format!("{name}: wrong source: {:?}", refused.failed));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
