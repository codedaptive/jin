// codechi:test zit
use cjin_runner::RunFault;

#[test]
fn worktree_top_wraps_gits_own_text_and_passes_a_tool_fault_through() {
    let dir = tempfile::tempdir().unwrap();
    let non_repo = dir.path();
    let RunFault::Failed(error) = cjin_repo_git::worktree_top(non_repo).unwrap_err() else { panic!("unexpected stop") };
    assert!(error.starts_with(&format!("{} is not in a git worktree (", non_repo.display())), "{error}");
    assert!(error.contains("not a git repository"), "{error}");
    assert!(error.ends_with(")."), "{error}");

    let missing = non_repo.join("missing");
    let RunFault::Failed(error) = cjin_repo_git::worktree_top(&missing).unwrap_err() else { panic!("unexpected stop") };
    assert!(error.starts_with(&format!("{} is not in a git worktree (", missing.display())), "{error}");
    assert!(error.ends_with(")."), "{error}");
    #[cfg(unix)]
    assert!(error.contains("cannot change to"), "{error}");

    #[cfg(unix)]
    {
        let empty_bin = non_repo.join("empty-bin");
        std::fs::create_dir(&empty_bin).unwrap();
        std::env::set_var("PATH", empty_bin);
        let RunFault::Failed(error) = cjin_repo_git::worktree_top(non_repo).unwrap_err() else { panic!("unexpected stop") };
        assert!(error.starts_with("4:git "), "{error}");
        assert!(error.contains("could not start"), "{error}");
        assert!(error.contains("tool fault: git"), "{error}");
        assert!(!error.contains("is not in a git worktree"), "{error}");
    }
}
