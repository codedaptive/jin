// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, ABSENT, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
use cjin_store::{Inventories, Observations, SavedRun};
use runner_fake::Fake;
use std::path::Path;
use store_memory::Memory;

struct Naming {
    inner: Fake,
    uncollected: Vec<Uncollected>,
}

impl Runner for Naming {
    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.tool_versions(runner, root)
    }
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let mut found = self.inner.list(runner, root)?;
        found.uncollected = self.uncollected.clone();
        Ok(found)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.inner.run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.stored_file_of(case)
    }
    fn chain(&self, case: &TestCase) -> Chain {
        self.inner.chain(case)
    }
}

struct Call {
    uncollected: &'static [&'static str],
    bad_hash: &'static str,
    relisted: &'static [&'static str],
    unreadable: &'static [&'static str],
    readable: bool,
}

#[test]
fn unreadable_uncollected_file_is_carried() {
    const TEST: &str = "r:p/test_a.py::test_a";
    const BAD: &[&str] = &["p/test_bad.py"];
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let table: [(&str, &[Call]); 5] = [
        ("carried", &[Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD, readable: false }]),
        ("still unreadable", &[
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD, readable: false },
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD, readable: false },
        ]),
        ("readable again", &[
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD, readable: false },
            Call { uncollected: &[], bad_hash: "y", relisted: &["r:p"], unreadable: &[], readable: false },
        ]),
        ("no unreadable file keeps answering", &[
            Call { uncollected: &[], bad_hash: "x", relisted: &["r:p"], unreadable: &[], readable: false },
            Call { uncollected: &[], bad_hash: "x", relisted: &[], unreadable: &[], readable: false },
        ]),
        ("readable and unreadable", &[
            Call { uncollected: BAD, bad_hash: "x", relisted: &[], unreadable: BAD, readable: true },
            Call { uncollected: BAD, bad_hash: "x", relisted: &[], unreadable: BAD, readable: true },
        ]),
    ];
    let mut wrong = Vec::new();
    for (row, calls) in table {
        let db = Memory::default();
        for (at, call) in calls.iter().enumerate() {
            let runner = Naming {
                inner: Fake {
                    rows: vec![Row::new(WT, "p/test_a.py", "h")],
                    results: [(TEST.to_string(), Err(RunError::unknown(TEST)))].into(),
                    ..Fake::default()
                },
                uncollected: call.uncollected.iter()
                    .map(|path| Uncollected { path: path.to_string(), output: "ImportError".into(), unreadable: true })
                    .chain(call.readable.then(|| Uncollected {
                        path: "p/test_broken.py".into(), output: "ImportError".into(), unreadable: false,
                    })).collect(),
            };
            let current = |row: &Row| (if row.name == "p/test_a.py" { "h" } else { call.bad_hash }).to_string();
            let (tests, relisted, _, refused) =
                cjin_discovery::discover_picked(&configs, &|_| &runner, &|_| {}, &current, &db, &|_| false).unwrap();
            let ids: Vec<_> = tests.iter().map(|test| test.id.as_str()).collect();
            let expected_uncollected = if call.readable {
                vec![cjin_discovery::UncollectedFile {
                    source: "r:p".into(),
                    root: "p".into(), tool: "pytest".into(), path: "p/test_broken.py".into(), output: "ImportError".into(),
                    stranded: vec![],
                }]
            } else {
                vec![]
            };
            if ids != [TEST] || relisted != call.relisted || refused.unreadable != call.unreadable
                || refused.uncollected != expected_uncollected
                || !refused.failed.is_empty() || !refused.messages.is_empty() || refused.fatal.is_some()
            {
                wrong.push(format!("{row}, call {}: tests {ids:?}, relisted {relisted:?}, {refused:?}", at + 1));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn unpicked_readable_uncollected_file_carries_gone_reader() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let db = Memory::default();
    let rows = [Row::new(WT, "a/src.py", "old")];
    db.save_inventory_needing("py:a", "inventory", &rows, &["py:a/test_broken.py::test_broken".into()], &[], None).unwrap();
    db.save_run(&SavedRun {
        test: "py:a/test_broken.py::test_broken", key: "new", rows: &rows, duration_ms: 1, platform: "p",
        outcome: "pass", output: "", caller: "test", group: None, reason: None,
    }).unwrap();
    let runner = Naming {
        inner: Fake::default(),
        uncollected: vec![Uncollected { path: "a/test_broken.py".into(), output: "ImportError".into(), unreadable: false }],
    };
    let result = cjin_discovery::discover_picked(&configs, &|_| &runner, &|_| {}, &|_| ABSENT.into(), &db, &|_| false);
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.uncollected, vec![cjin_discovery::UncollectedFile {
        source: "py:a".into(),
        root: "a".into(), tool: "pytest".into(), path: "a/test_broken.py".into(), output: "ImportError".into(),
        stranded: vec!["py:a/test_broken.py::test_broken tests a/src.py, which no longer exists. Delete the test or point it at the new file.".into()],
    }]);
    assert!(!refused.failed.iter().any(|root| root == "py:a"), "{:?}", refused.failed);
}
