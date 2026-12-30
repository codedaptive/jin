use crate::tool_listing::ToolListing;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, RunFault, Runner, TestRun, Uncollected};
use std::path::Path;

struct Stub(Result<&'static str, ListingError>);

impl Runner for Stub {
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        let id = self.0.clone()?;
        let named = Uncollected { path: "a/broken.py".into(), output: "boom".into(), unreadable: false };
        Ok(Discovery {
            tests: vec![id.into()], rows: vec![Row::new(WT, "a/input", "v1")], uncollected: vec![named], ..Discovery::default()
        })
    }
    fn file_of(&self, _: &TestCase) -> Result<String, RunFault> { Ok("a/test_one.py".into()) }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { unreachable!() }
    fn chain(&self, _: &TestCase) -> Chain { unreachable!() }
}

fn listed(stub: &Stub) -> (ToolListing, Result<Discovery, Box<ListingError>>) {
    let runner = RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None };
    let mut made = ToolListing::default();
    let listed = made.list(stub, &runner, "a").map_err(Box::new);
    (made, listed)
}

#[test]
fn a_listing_names_its_test_files_and_keeps_its_rows_as_reads() {
    let (made, listed) = listed(&Stub(Ok("py:a/test_one.py::test_one")));
    assert_eq!(made.reads(&listed), [Row::new(WT, "a/input", "v1")]);
    assert_eq!(made.test_files, [("py:a/test_one.py::test_one".to_owned(), "a/test_one.py".to_owned())]);
    assert_eq!(made.named.len(), 1);
    assert!(listed.is_ok_and(|found| found.uncollected.is_empty()));
}

#[test]
fn a_listing_whose_files_cannot_be_named_keeps_its_rows_as_reads() {
    let (made, listed) = listed(&Stub(Ok("rs:not-this-runner")));
    assert!(matches!(listed.as_ref().map_err(|error| &**error), Err(ListingError::Fatal(_))));
    assert_eq!(made.reads(&listed), [Row::new(WT, "a/input", "v1")]);
    assert!(made.test_files.is_empty());
}

#[test]
fn a_failed_listing_keeps_the_reads_of_its_failure() {
    let reads = vec![Row::new(WT, "a/broken.py", "v2")];
    let (made, listed) = listed(&Stub(Err(ListingError::Failed { message: "1:failed".into(), reads: reads.clone() })));
    assert_eq!(made.reads(&listed), reads);
}
