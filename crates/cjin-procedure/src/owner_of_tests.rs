use crate::owner_of::owner_of;
use crate::Runners;
use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, TestRun};
use std::sync::atomic::{AtomicUsize, Ordering};

struct StandInRunner {
    file: Result<String, RunFault>,
    holder: Option<String>,
    holder_asked: AtomicUsize,
}

impl Runner for StandInRunner {
    fn tool_versions(&self, _: &RunnerConfig, _: &std::path::Path) -> Option<Vec<(String, String)>> {
        todo!()
    }

    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        todo!()
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        todo!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        todo!()
    }

    fn file_of(&self, _: &TestCase) -> Result<String, RunFault> {
        self.file.clone()
    }

    fn holder_of(&self, _: &TestCase) -> Option<String> {
        self.holder_asked.fetch_add(1, Ordering::SeqCst);
        self.holder.clone()
    }

    fn chain(&self, _: &TestCase) -> Chain {
        todo!()
    }
}

impl Runners for StandInRunner {
    fn runner(&self, _: &str) -> &dyn Runner {
        self
    }
}

#[test]
fn owner_of_takes_the_declared_holder_of_a_test_placed_in_a_folder() {
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "sw".into(), kind: "swift".into(), roots: Vec::new(), program: None }],
        ..JinConfig::default()
    };
    let (test, folder, held, other) = ("sw:a/T/::T.S/t()", "a/T/", "a/T/Held.swift", "a/T/Other.swift");
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    for (label, test, file, holder, asks, expected) in [
        ("a file", test, Ok(other), Some(held), true, Ok(Some(other))),
        ("a folder with a declared holder", test, Ok(folder), Some(held), true, Ok(Some(held))),
        ("a folder with no declared read", test, Ok(folder), Some(held), false, Ok(Some(folder))),
        ("a folder with an undeclared holder", test, Ok(folder), Some(other), true, Ok(Some(folder))),
        ("a holder read failed", test, Ok(folder), Some("a/T/Unreadable.swift"), true, Err("read failed")),
        ("a folder with no holder", test, Ok(folder), None, true, Ok(Some(folder))),
        ("no runner's test", "py:a/test_x.py::t", Ok(folder), Some(held), true, Ok(None)),
        ("no file told", test, Err("cannot tell"), None, true, Err("cannot tell")),
    ] {
        let runner = StandInRunner {
            file: file.map(String::from).map_err(failed),
            holder: holder.map(String::from),
            holder_asked: AtomicUsize::new(0),
        };
        let declared = |file: &str| match file {
            "a/T/Unreadable.swift" => Err("read failed".into()),
            _ => Ok(file == held),
        };
        let owner = owner_of(&config, &runner, test, if asks { Some(&declared) } else { None });
        assert_eq!(owner, expected.map(|file| file.map(String::from)).map_err(failed), "{label}");
        assert!(asks || runner.holder_asked.load(Ordering::SeqCst) == 0, "{label}: holder_of was asked");
    }
}
