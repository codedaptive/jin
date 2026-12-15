// codechi:test zut
use cjin_repo_git::{git_lines, open_repo, read_tree};
#[test]
fn rejects_non_worktree_and_unknown_tree() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(open_repo(tmp.path()).is_err());
    assert!(git_lines(tmp.path(), &["rev-parse", "HEAD"]).is_err());
    assert!(read_tree(tmp.path(), "missing").is_err());
}

#[test]
fn lowest_root_and_commit_states_survive_worktree_changes() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    let git = |args: &[&str]| {
        git_lines(
            &top,
            &["-c", "user.name=Fixture", "-c", "user.email=test@example.invalid"]
                .into_iter()
                .chain(args.iter().copied())
                .collect::<Vec<_>>(),
        )
        .unwrap()
    };
    git(&["init", "-q"]);
    std::fs::create_dir(top.join("dir")).unwrap();
    std::fs::write(top.join("dir/file"), "original").unwrap();
    std::fs::write(top.join("tool"), "executable").unwrap();
    git(&["add", "dir/file", "tool"]);
    git(&["update-index", "--chmod=+x", "tool"]);
    let tree = &git(&["write-tree"])[0];
    let mut roots = ["first", "second"].map(|name| git(&["commit-tree", tree, "-m", name]).remove(0));
    roots.sort();
    let merge = &git(&["commit-tree", tree, "-p", &roots[1], "-p", &roots[0], "-m", "merge"])[0];
    git(&["update-ref", "HEAD", merge]);
    assert_eq!(open_repo(&top.join("dir")).unwrap().id, roots[0]);
    std::fs::write(top.join("dir/file"), "edited").unwrap();
    let snapshot = read_tree(&top, merge).unwrap();
    assert_eq!(snapshot.state("dir"), "d");
    assert_eq!(snapshot.state("dir/file"), git(&["rev-parse", "HEAD:dir/file"])[0]);
    assert_eq!(snapshot.state("tool"), format!("{}+x", git(&["rev-parse", "HEAD:tool"])[0]));
    assert_eq!(snapshot.state("absent"), "-");
    assert_eq!(snapshot.members["dir"], ["file".into()].into());
}
