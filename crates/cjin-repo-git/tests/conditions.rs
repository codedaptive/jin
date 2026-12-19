// codechi:test zut
use cjin_repo_git::{git_lines, open_repo, read_tree, worktree_top};
#[test]
fn rejects_non_worktree_and_unknown_tree() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(open_repo(tmp.path()).is_err());
    assert!(git_lines(tmp.path(), &["rev-parse", "HEAD"]).is_err());
    assert!(read_tree(tmp.path(), "missing").is_err());
}

#[test]
fn a_shallow_clone_gives_its_worktree_top_but_faults_on_the_id() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let source = base.join("source");
    std::fs::create_dir(&source).unwrap();
    let git = |at: &std::path::Path, args: &[&str]| {
        git_lines(at, &["-c", "user.name=Fixture", "-c", "user.email=test@example.invalid"].into_iter().chain(args.iter().copied()).collect::<Vec<_>>())
            .unwrap()
    };
    git(&source, &["init", "-q"]);
    git(&source, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(&source, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let url = format!("file://{}", source.display());
    git(&base, &["clone", "-q", "--depth", "1", &url, "shallow"]);
    let shallow = base.join("shallow");
    std::fs::create_dir(shallow.join("sub")).unwrap();
    assert_eq!(worktree_top(&shallow.join("sub")).unwrap(), shallow);
    assert_eq!(
        open_repo(&shallow).unwrap_err(),
        "4:This is a shallow clone: it hides the repository's first commit, which is the repository's id.\n\
         tool fault: shallow-clone; slower path: git fetch --unshallow, then the same command"
    );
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

/// Ruling 83: many blobs are read with one git process; an id git does not hold, or one that is not a blob id, is
/// left out, and bytes with no line end or with line ends inside them come back as they are.
#[test]
fn blobs_are_read_together_and_a_missing_one_is_left_out() {
    use cjin_repo::Repository;
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    git_lines(&top, &["init", "-q"]).unwrap();
    std::fs::write(top.join("a"), "one\ntwo\n").unwrap();
    std::fs::write(top.join("b"), "no line end").unwrap();
    let a = git_lines(&top, &["hash-object", "-w", "a"]).unwrap().remove(0);
    let b = git_lines(&top, &["hash-object", "-w", "b"]).unwrap().remove(0);
    let missing = "0123456789012345678901234567890123456789".to_string();
    let read = cjin_repo_git::Git.blobs(&top, &[a.clone(), missing.clone(), b.clone(), "not-an-id".into()]);
    assert_eq!(read.get(&a).map(Vec::as_slice), Some(&b"one\ntwo\n"[..]));
    assert_eq!(read.get(&b).map(Vec::as_slice), Some(&b"no line end"[..]));
    assert_eq!(read.len(), 2, "{:?}", read.keys().collect::<Vec<_>>());
}
