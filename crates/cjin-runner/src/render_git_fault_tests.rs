use crate::{render_git_fault::render_git_fault, MetFault, RunFault, StepFault, StopKind};

#[test]
fn render_git_fault_names_the_tool_once_and_preserves_run_errors() {
    for (row, step, expected) in [
        ("git", StepFault::Tool(MetFault {
            fault: cjin_cases::ToolFault::new("git", "the same command once git answers"),
            cause: "git rev-parse HEAD: exited with 128: bad revision".into(),
            met: std::time::Instant::now(),
        }), RunFault::Failed("4:git rev-parse HEAD: exited with 128: bad revision; tool fault: git; slower path: the same command once git answers".into())),
        ("stop", StepFault::Run(RunFault::Stopped(StopKind::Bound, "at bound".into())),
            RunFault::Stopped(StopKind::Bound, "at bound".into())),
        ("failed", StepFault::Run(RunFault::Failed("4:failed".into())), RunFault::Failed("4:failed".into())),
    ] {
        assert_eq!(render_git_fault(step), expected, "{row}");
    }
}
