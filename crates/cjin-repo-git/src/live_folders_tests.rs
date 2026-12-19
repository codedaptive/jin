// codechi:test zut
use super::live_folders;
use std::path::PathBuf;

#[test]
fn reads_only_worktree_paths() {
    for (records, expected) in [
        (
            vec![
                "worktree /main", "HEAD abc", "branch refs/heads/main",
                "worktree /linked", "HEAD def", "detached", "locked for review",
                "worktree /missing", "HEAD abc", "prunable gitdir file points to non-existent location",
            ],
            vec![PathBuf::from("/main"), PathBuf::from("/linked"), PathBuf::from("/missing")],
        ),
        (vec!["worktree /café noir"], vec![PathBuf::from("/café noir")]),
        (vec![], vec![]),
    ] {
        assert_eq!(live_folders(&records.iter().copied().map(String::from).collect::<Vec<_>>()), expected, "{records:?}");
    }
}
