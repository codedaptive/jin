use crate::discover_all;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
use cjin_store::Inventories;
use store_memory::Memory;

struct Mixed;

impl Runner for Mixed {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Ok(Discovery {
            tests: vec!["rs:a/unit/lib::one".into()], ignored: vec![], rows: vec![Row::new(WT, "a/lib.rs", "1")],
        })
    }

    fn list_collected(&self, runner: &RunnerConfig, root: &str) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        Ok((self.list(runner, root)?, vec![Uncollected { path: "a/tests/b.rs".into(), output: "bad name".into() }]))
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
}

#[test]
fn partial_listing_is_not_reusable_as_complete() {
    let db = Memory::default();
    let config = RunnerConfig { name: "rs".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
    let (tests, _, _, refused) = discover_all(&[config], &|_| &Mixed, &|_| {}, &|_| "1".into(), &db).unwrap();
    assert_eq!(tests[0].id, "rs:a/unit/lib::one");
    assert!(refused.failed.is_empty());
    assert_eq!(refused.uncollected, vec![("rs:a".into(), Uncollected {
        path: "a/tests/b.rs".into(), output: "bad name".into(),
    })]);
    assert!(db.inventories_of("rs:a").unwrap().is_empty());
}
