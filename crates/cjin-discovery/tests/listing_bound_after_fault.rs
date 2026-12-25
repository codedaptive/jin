// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use store_memory::Memory;

const ERROR: &str = "4:a listing was stopped at the 360 s deadline, with every process it started.\ntool fault: listing-timeout; slower path: a longer [limits] build";

struct Fake(AtomicUsize);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        match root {
            "a" => Err(ListingError::Fatal(ERROR.into())),
            "b" => {
                cjin_runner::bound_invocation(std::time::Instant::now());
                Ok(Discovery { tests: vec![], ignored: vec![], rows: vec![] })
            }
            _ => panic!("unexpected listing of {}", root),
        }
    }

    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        unreachable!()
    }

    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn listing_bound_preserves_an_earlier_fault() {
    let db = Memory::default();
    let configs = [RunnerConfig { name: "s".into(), kind: "swift".into(), roots: vec!["a".into(), "b".into(), "c".into(), "d".into()], program: None }];
    let runner = Fake(AtomicUsize::new(0));
    let result = discover_picked(&configs, &|_| &runner, &|_| {}, &|_| "1".into(), &db, &|_| false);
    assert_eq!(runner.0.load(Ordering::SeqCst), 2);
    assert!(result.is_ok(), "expected discovery to preserve the earlier fault, got {result:?}");
    let (_, _, _, refused) = result.unwrap();
    assert_eq!(refused.faulted, [("s:a".to_string(), ERROR[2..].to_string())]);
    let (source, text) = refused.stopped.unwrap();
    assert_eq!(source, "s:c");
    assert!(!text.starts_with("4:"), "{text}");
    assert!(text.contains("stopped at the bound"), "{text}");
    assert!(text.contains("s:c"), "{text}");
    assert!(text.contains("s:d"), "{text}");
    assert!(!text.contains("s:a"), "{text}");
    assert!(!text.contains("s:b"), "{text}");
}
