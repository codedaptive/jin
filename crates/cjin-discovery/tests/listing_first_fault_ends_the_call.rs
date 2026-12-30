// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_rows::{Row, ABSENT, WT};
use cjin_store::{Inventories, Observations, SavedRun};
use std::path::Path;
use store_memory::Memory;

struct Fake(Vec<(&'static str, &'static str)>);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let (_, text) = self.0.iter().find(|(path, _)| *path == root).unwrap();
        Err(ListingError::Fatal((*text).into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

struct PendingAfterFault;

impl Runner for PendingAfterFault {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        match root {
            "a" => Err(ListingError::Fatal("a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into())),
            "b" => Err(ListingError::Pending { faults: vec![], message: "boom".into(), tracer_reason: None, tests: vec![], stop: None, unkept: None }),
            _ => unreachable!(),
        }
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn listing_first_fault_ends_the_call() {
    for (name, listings, fatal, fatal_source, faulted, messages, failed) in [
        (
            "tagged then untagged",
            vec![
                ("a", "4:a could not run\ntool fault: tool-missing; slower path: install it"),
                ("b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            None,
            None,
            vec![
                ("s:a", "a could not run\ntool fault: tool-missing; slower path: install it"),
                ("s:b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            vec![],
            vec!["s:a", "s:b"],
        ),
        (
            "untagged then tagged",
            vec![
                ("a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("b", "4:b could not run\ntool fault: tool-missing; slower path: install it"),
            ],
            None,
            None,
            vec![
                ("s:a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("s:b", "b could not run\ntool fault: tool-missing; slower path: install it"),
            ],
            vec![],
            vec!["s:a", "s:b"],
        ),
        (
            "tagged then untagged then build",
            vec![
                ("a", "4:a could not run\ntool fault: tool-missing; slower path: install it"),
                ("b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("c", "1:c does not compile"),
            ],
            Some("1:c does not compile"),
            Some("s:c"),
            vec![
                ("s:a", "a could not run\ntool fault: tool-missing; slower path: install it"),
                ("s:b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            vec!["s:c: 1:c does not compile"],
            vec!["s:a", "s:b", "s:c"],
        ),
        (
            "untagged then tagged then build",
            vec![
                ("a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("b", "4:b could not run\ntool fault: tool-missing; slower path: install it"),
                ("c", "1:c does not compile"),
            ],
            Some("1:c does not compile"),
            Some("s:c"),
            vec![
                ("s:a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("s:b", "b could not run\ntool fault: tool-missing; slower path: install it"),
            ],
            vec!["s:c: 1:c does not compile"],
            vec!["s:a", "s:b", "s:c"],
        ),
    ] {
        let configs = [RunnerConfig {
            name: "s".into(),
            kind: "swift".into(),
            roots: listings.iter().map(|(root, _)| (*root).into()).collect(),
            program: None,
        }];
        let runner = Fake(listings);
        let (_, _, _, refused) = discover_picked(
            &configs, &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
        ).unwrap();
        assert_eq!(refused.fatal.as_deref(), fatal, "{name}: fatal");
        assert_eq!(refused.fatal_source.as_deref(), fatal_source, "{name}: fatal source");
        assert_eq!(
            refused.faulted.iter().map(|(source, text)| (source.as_str(), text.as_str())).collect::<Vec<_>>(),
            faulted,
            "{name}: faulted",
        );
        assert_eq!(refused.messages, messages, "{name}: messages");
        assert_eq!(refused.failed, failed, "{name}: failed");
    }
}

#[test]
fn picked_gone_stop_outranks_an_earlier_untagged_fault() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let rows = [Row::new(WT, "b/a.py", "old")];
    db.save_inventory_needing("s:b", "k", &rows, &["s:t".into()], &[], None, &[("s:t".into(), "b/Tests/T.swift".into())]).unwrap();
    db.save_run(&SavedRun {
        test: "s:t", key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &PendingAfterFault, &|_| {}, &|_| ABSENT.into(), &MissingStore::new(&db), &|test| test == "s:t",
    ).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:s:t tests b/a.py, which no longer exists. Delete the test or point it at the new file.\nboom"));
    assert_eq!(refused.fatal_source.as_deref(), Some("s:b"));
    assert_eq!(refused.faulted, [("s:a".into(), "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin".into())]);
    assert_eq!(refused.failed, ["s:a", "s:b"]);
}

#[test]
fn picked_gone_stop_after_an_earlier_stop_keeps_its_own_line() {
    struct PendingAfterStop;
    impl Runner for PendingAfterStop {
        fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
            match root {
                "a" => Err(ListingError::Fatal("1:a does not compile".into())),
                "b" => Err(ListingError::Pending { faults: vec![], message: "boom".into(), tracer_reason: None, tests: vec![], stop: None, unkept: None }),
                _ => unreachable!(),
            }
        }
        fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
        fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
        fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
        fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    }
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let rows = [Row::new(WT, "b/a.py", "old")];
    db.save_inventory_needing("s:b", "k", &rows, &["s:t".into()], &[], None, &[("s:t".into(), "b/Tests/T.swift".into())]).unwrap();
    db.save_run(&SavedRun {
        test: "s:t", key: "k", rows: &rows, duration_ms: Some(1), platform: "p", outcome: "pass",
        output: "", caller: "test", group: None, reason: None,
    }, &[]).unwrap();
    let (_, _, _, refused) = discover_picked(
        &configs, &configs, &|_| &PendingAfterStop, &|_| {}, &|_| ABSENT.into(), &MissingStore::new(&db), &|test| test == "s:t",
    ).unwrap();
    assert_eq!(refused.fatal.as_deref(), Some("1:a does not compile"));
    assert_eq!(refused.fatal_source.as_deref(), Some("s:a"));
    assert_eq!(refused.messages, [
        "s:a: 1:a does not compile",
        "s:b: s:t tests b/a.py, which no longer exists. Delete the test or point it at the new file.\nboom",
    ]);
    assert_eq!(refused.failed, ["s:a", "s:b"]);
}
