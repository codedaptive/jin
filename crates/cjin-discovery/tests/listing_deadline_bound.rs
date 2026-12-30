// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::{discover_picked, MissingStore};
use cjin_rows::{Row, WT};
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use cjin_store::Inventories;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

const ERROR: &str = "4:swift build was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build";
struct Swift(AtomicUsize);
struct Cargo;
impl Runner for Swift {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 1 { cjin_runner::bound_invocation(std::time::Instant::now()); }
        Err(ListingError::Fatal(ERROR.into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}
impl Runner for Cargo {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        Ok(Discovery { rows: vec![Row::new(WT, "b", "1")], tests: vec!["r:b/unit/lib::one".into()], ..Discovery::default() })
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}
#[test]
fn a_deadline_faults_its_root_and_the_bound_ends_the_call() {
    let db = Memory::default();
    let configs = [
        RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into()], program: None },
        RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["b".into()], program: None },
    ];
    let swift = Swift(AtomicUsize::new(0));
    let cargo = Cargo;
    let discover = || discover_picked(
        &configs, &configs, &|kind| if kind == "swift" { &swift } else { &cargo },
        &|_| {}, &|_| "1".into(), &MissingStore::new(&db), &|_| false,
    );
    let (tests, listed, _, refused) = discover().unwrap();
    assert_eq!(refused.failed, ["s:a"]);
    assert_eq!(refused.faulted, [("s:a".to_string(), ERROR[2..].to_string())]);
    assert!(refused.messages.is_empty());
    assert!(refused.fatal.is_none());
    assert_eq!(tests.iter().map(|test| test.id.as_str()).collect::<Vec<_>>(), ["r:b/unit/lib::one"]);
    assert_eq!(listed, ["r:b"]);
    assert!(db.inventories_of("s:a").unwrap().is_empty());
    let (_, _, _, refused) = discover().unwrap();
    assert_eq!(refused.faulted, [("s:a".to_string(), "swift build was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build".to_string())]);
    assert_eq!(refused.stopped, None);
    assert_eq!(refused.failed, ["s:a"]);
}
