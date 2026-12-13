use cjin_repo_git::{git_lines, open_repo, read_tree};
#[test]
fn rejects_non_worktree_and_unknown_tree() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(open_repo(tmp.path()).is_err());
    assert!(git_lines(tmp.path(), &["rev-parse", "HEAD"]).is_err());
    assert!(read_tree(tmp.path(), "missing").is_err());
}
