// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use store_memory::Memory;

struct Stop(String);
impl Runner for Stop {
    fn list(&self, _: &RunnerConfig, _: &str) -> Result<Discovery, ListingError> {
        cjin_runner::request_stop();
        Err(ListingError::Fatal(self.0.clone()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
}

#[test]
fn stopped_listing_fault_keeps_bounded_diagnosis() {
    let configs = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let runner = Stop(format!("4:{diagnosis}\ntool fault: listing-timeout; slower path: run it again"));
    let error = cjin_discovery::discover_picked(
        &configs, &|_| &runner, &|_| {}, &|_| "1".into(), &Memory::default(), &|_| false,
    ).unwrap_err();
    assert_eq!(error, "4:10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60\n\
        tool fault: listing-timeout; slower path: run it again");
}
