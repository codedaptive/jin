// codechi:test zut
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun, Uncollected};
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
        self.inner.list(runner, root)
    }
    fn list_naming_unreadable(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        Ok((self.inner.list(runner, root)?, self.uncollected.clone()))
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
}

#[test]
fn unreadable_uncollected_file_is_carried() {
    const TEST: &str = "r:p/test_a.py::test_a";
    const BAD: &[&str] = &["p/test_bad.py"];
    let configs = [RunnerConfig { name: "r".into(), kind: "pytest".into(), roots: vec!["p".into()], program: None }];
    let table: [(&str, &[Call]); 4] = [
        ("carried", &[Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD }]),
        ("still unreadable", &[
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD },
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD },
        ]),
        ("readable again", &[
            Call { uncollected: BAD, bad_hash: "x", relisted: &["r:p"], unreadable: BAD },
            Call { uncollected: &[], bad_hash: "y", relisted: &["r:p"], unreadable: &[] },
        ]),
        ("no unreadable file keeps answering", &[
            Call { uncollected: &[], bad_hash: "x", relisted: &["r:p"], unreadable: &[] },
            Call { uncollected: &[], bad_hash: "x", relisted: &[], unreadable: &[] },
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
                    .map(|path| Uncollected { path: path.to_string(), output: "ImportError".into() }).collect(),
            };
            let current = |row: &Row| (if row.name == "p/test_a.py" { "h" } else { call.bad_hash }).to_string();
            let (tests, relisted, _, refused) =
                cjin_discovery::discover_picked(&configs, &|_| &runner, &|_| {}, &current, &db, &|_| false).unwrap();
            let ids: Vec<_> = tests.iter().map(|test| test.id.as_str()).collect();
            if ids != [TEST] || relisted != call.relisted || refused.unreadable != call.unreadable
                || !refused.failed.is_empty() || !refused.messages.is_empty() || refused.fatal.is_some()
            {
                wrong.push(format!("{row}, call {}: tests {ids:?}, relisted {relisted:?}, {refused:?}", at + 1));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
