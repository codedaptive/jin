use cjin_evaluator::SetupFault;

pub(crate) fn worktree_unresolved(faults: Vec<SetupFault>) -> String {
    let causes: Vec<String> = faults.into_iter().map(|fault| match fault {
        SetupFault::WorktreeUnresolved { folder, error } => format!("{}: {error}", folder.display()),
    }).collect();
    crate::tool_fault::tool_fault(
        "worktree-unresolved", "The same command from the worktree opened by its real path", &causes.join("\n"),
    )
}
