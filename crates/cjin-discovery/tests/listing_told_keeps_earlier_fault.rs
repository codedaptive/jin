// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::MissingStore;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::path::Path;
use store_memory::Memory;

struct FaultThenStop;
impl Runner for FaultThenStop {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        if root == "a" {
            let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
            return Err(ListingError::Fatal(format!("4:{diagnosis}\ntool fault: tool-missing; slower path: install it")));
        }
        cjin_runner::request_stop();
        Err(ListingError::Fatal("4:tool fault: listing-timeout; slower path: run it again".into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
    fn chain(&self, _: &TestCase) -> Chain { Chain::NoChain }
    fn tool_versions(&self, _: &RunnerConfig, _: &Path) -> Option<Vec<(String, String)>> { None }
}

#[test]
fn fatal_after_told_keeps_both_faults() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None }];
    let (_, _, _, refused) = cjin_discovery::discover_picked(
        &configs, &configs, &|_| &FaultThenStop, &|_| {}, &|_| "1".into(), &MissingStore::new(&Memory::default()), &|_| false,
    ).unwrap();
    assert_eq!(refused.faulted, [("py:a".to_string(), "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60\n\
        tool fault: tool-missing; slower path: install it".to_string()),
        ("py:b".to_string(), "tool fault: listing-timeout; slower path: run it again".to_string())]);
    assert_eq!(refused.stopped, None);
}
