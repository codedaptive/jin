// codechi:test zut
use crate::git_fault::git_fault;
use cjin_runner::{RunFault, StopKind};

#[test]
fn git_fault_names_the_git_tool_fault_and_passes_stops_through() {
    let told = "git ls-files was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound = "git ls-files was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let kept = "4:tracked files: bad record\ntool fault: git; slower path: the same command once git answers";
    let runner = "4:git ls-files -z: timed out after 30 s; tool fault: git; slower path: the same command once git answers";
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    for (error, expected) in [
        (failed("tracked files: bad record"), failed(kept)),
        (failed("4:tracked files: bad record"), failed(kept)),
        (stopped(StopKind::Ended, told), stopped(StopKind::Ended, told)),
        (stopped(StopKind::Refused, told), stopped(StopKind::Refused, told)),
        (stopped(StopKind::Bound, bound), stopped(StopKind::Bound, bound)),
        (failed(kept), failed(kept)),
        (failed(runner), failed("4:git ls-files -z: timed out after 30 s\ntool fault: git; slower path: the same command once git answers")),
        (failed("git log: no tool fault: git; here"),
            failed("4:git log: no tool fault: git; here\ntool fault: git; slower path: the same command once git answers")),
    ] {
        let faulted = git_fault(error.clone());
        assert_eq!(faulted, expected, "{error:?}");
        if let RunFault::Failed(text) = &faulted {
            assert_eq!(cjin_cases::ToolFault::from_text(text).map(|fault| fault.reason), Some("git".to_owned()), "{error:?}");
        }
    }
}
