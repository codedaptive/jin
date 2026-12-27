// codechi:test zut
use crate::launches::Launches;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, TestRun};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct StandIn<'a> {
    launches: &'a AtomicUsize,
    calls: Mutex<Vec<(&'static str, usize)>>,
}

impl StandIn<'_> {
    fn record(&self, method: &'static str) {
        self.calls.lock().unwrap().push((method, self.launches.load(Ordering::SeqCst)));
    }
}

impl Runner for StandIn<'_> {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> {
        self.record("tool_versions");
        Some(vec![("tool".into(), "version".into())])
    }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        self.record("list");
        Ok(Discovery { tests: vec!["listed".into()], ..Discovery::default() })
    }

    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        self.record("run");
        Ok(test_run(&case.id))
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.record("run_file");
        Ok(cases.iter().map(|case| test_run(&case.id)).collect())
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        self.record("stored_file_of");
        Ok(Some("stored.py".into()))
    }

    fn file_of(&self, _: &TestCase) -> Result<String, RunFault> {
        self.record("file_of");
        Ok("placed.py".into())
    }

    fn chain(&self, _: &TestCase) -> Chain {
        self.record("chain");
        Chain::CannotTell
    }
}

fn test_run(id: &str) -> TestRun {
    TestRun {
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None, fault: None,
        why: String::new(), output: id.into(), duration_ms: 0, rows: vec![], group: None, untracked: vec![],
    }
}

#[test]
fn only_run_and_run_file_launch() {
    for (method, with_hook, expected) in [
        ("run", true, 1),
        ("run_file", true, 1),
        ("list", true, 0),
        ("file_of", true, 0),
        ("stored_file_of", true, 0),
        ("chain", true, 0),
        ("tool_versions", true, 0),
        ("run_file", false, 0),
    ] {
        let launches = AtomicUsize::new(0);
        let hook = || { launches.fetch_add(1, Ordering::SeqCst); };
        let inner = StandIn { launches: &launches, calls: Mutex::new(vec![]) };
        let runner = Launches::new(inner);
        let runner = if with_hook { runner.with_launch(&hook) } else { runner };
        let case = TestCase { id: "py:test.py::one".into(), runner: "py".into(), kind: TestKind::Pytest { node: "test.py::one".into() } };
        let config = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec![], program: None };
        match method {
            "run" => assert_eq!(runner.run(&case).unwrap(), test_run("py:test.py::one")),
            "run_file" => assert_eq!(runner.run_file(&[&case]).unwrap(), vec![test_run("py:test.py::one")]),
            "list" => assert_eq!(runner.list(&config, ".").unwrap().tests, ["listed"]),
            "file_of" => assert_eq!(runner.file_of(&case).unwrap(), "placed.py"),
            "stored_file_of" => assert_eq!(runner.stored_file_of(&case).unwrap().as_deref(), Some("stored.py")),
            "chain" => assert_eq!(runner.chain(&case), Chain::CannotTell),
            "tool_versions" => assert_eq!(runner.tool_versions(&config, Path::new(".")), Some(vec![("tool".into(), "version".into())])),
            _ => unreachable!(),
        }
        assert_eq!(launches.load(Ordering::SeqCst), expected, "{method}, hook={with_hook}");
        assert_eq!(*runner.inner().calls.lock().unwrap(), vec![(method, expected)], "{method}, hook={with_hook}");
    }
}
