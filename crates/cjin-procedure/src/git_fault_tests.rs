// codechi:test zut
use crate::git_fault::git_fault;

#[test]
fn git_fault_names_the_git_tool_fault_and_passes_stops_through() {
    let told = "git ls-files was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let bound = "git ls-files was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    let kept = "4:tracked files: bad record\ntool fault: git; slower path: the same command once git answers";
    let runner = "4:git ls-files -z: timed out after 30 s; tool fault: git; slower path: the same command once git answers";
    for (error, expected) in [
        ("tracked files: bad record", kept),
        ("4:tracked files: bad record", kept),
        (told, told),
        (bound, bound),
        (kept, kept),
        (runner, "4:git ls-files -z: timed out after 30 s\ntool fault: git; slower path: the same command once git answers"),
        ("git log: no tool fault: git; here", "4:git log: no tool fault: git; here\ntool fault: git; slower path: the same command once git answers"),
    ] {
        let faulted = git_fault(error.into());
        assert_eq!(faulted, expected, "{error}");
        if expected.contains("tool fault:") {
            assert_eq!(cjin_cases::ToolFault::from_text(&faulted).map(|fault| fault.reason), Some("git".to_owned()), "{error}");
        }
    }
}
