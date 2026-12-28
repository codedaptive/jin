// codechi:test zit
use cjin_repo_git::{git_lines, open_repo, read_tree, worktree_top};
use cjin_runner::RunFault;
type Case<'a> = (&'a str, &'a [&'a [&'a str]], Option<(&'a str, bool)>);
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
    let base = std::path::PathBuf::from(dir.path().canonicalize().unwrap().to_str().unwrap().trim_start_matches(r"\\?\"));
    let source = base.join("source");
    std::fs::create_dir(&source).unwrap();
    let git = |at: &std::path::Path, args: &[&str]| {
        git_lines(at, &["-c", "user.name=Fixture", "-c", "user.email=test@example.invalid"].into_iter().chain(args.iter().copied()).collect::<Vec<_>>())
            .unwrap()
    };
    git(&source, &["init", "-q"]);
    git(&source, &["commit", "-q", "--allow-empty", "-m", "first"]);
    git(&source, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let url = format!("file:///{}", source.to_str().unwrap().replace('\\', "/").trim_start_matches('/'));
    git(&base, &["clone", "-q", "--depth", "1", &url, "shallow"]);
    let shallow = base.join("shallow");
    std::fs::create_dir(shallow.join("sub")).unwrap();
    assert_eq!(worktree_top(&shallow.join("sub")).unwrap(), shallow);
    let RunFault::Failed(text) = open_repo(&shallow).unwrap_err() else { panic!("unexpected stop") };
    assert_eq!(
        text,
        "4:This is a shallow clone: it hides the repository's first commit, which is the repository's id.\n\
         tool fault: shallow-clone; slower path: git fetch --unshallow, then the same command"
    );
}

#[test]
fn open_repo_gives_no_id_only_for_an_unborn_head() {
    let cases: [Case<'_>; 5] = [
        ("fresh init", &[&["init", "-q"]], None),
        (
            "orphan branch",
            &[&["init", "-q", "-b", "main"], &["commit", "-q", "--allow-empty", "-m", "first"], &["checkout", "-q", "--orphan", "other"]],
            None,
        ),
        (
            "missing object on a branch",
            &[&["init", "-q", "-b", "main", "--ref-format=files"], &["commit", "-q", "--allow-empty", "-m", "first"]],
            Some((".git/refs/heads/main", false)),
        ),
        (
            "missing object, detached",
            &[&["init", "-q"], &["commit", "-q", "--allow-empty", "-m", "first"]],
            Some((".git/HEAD", false)),
        ),
        (
            "tree HEAD",
            &[&["init", "-q"], &["commit", "-q", "--allow-empty", "-m", "first"]],
            Some((".git/HEAD", true)),
        ),
    ];
    let mut failed = Vec::new();
    for (name, commands, missing_ref) in cases {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = std::path::PathBuf::from(dir.path().canonicalize().unwrap().to_str().unwrap().trim_start_matches(r"\\?\"));
            for args in commands {
                git_lines(&top, &[
                    "-c", "user.name=Fixture", "-c", "user.email=test@example.invalid",
                ].into_iter().chain(args.iter().copied()).collect::<Vec<_>>()).unwrap();
            }
            if let Some((path, tree_head)) = missing_ref {
                let oid = if tree_head {
                    format!("{}\n", git_lines(&top, &["rev-parse", "HEAD^{tree}"]).unwrap()[0])
                } else {
                    "0123456789abcdef0123456789abcdef01234567\n".to_string()
                };
                std::fs::write(top.join(path), oid).unwrap();
                let RunFault::Failed(text) = open_repo(&top).unwrap_err() else { panic!("{name}: unexpected stop") };
                assert!(text.starts_with("4:"), "{name}: {text}");
                assert_eq!(text.lines().last(), Some("tool fault: git; slower path: the same command once git answers"), "{name}");
            } else {
                let repo = open_repo(&top).unwrap();
                assert_eq!(repo.top, worktree_top(&top).unwrap(), "{name}");
                assert_eq!(repo.id, None, "{name}");
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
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
    assert_eq!(open_repo(&top.join("dir")).unwrap().id, Some(roots[0].clone()));
    std::fs::write(top.join("dir/file"), "edited").unwrap();
    let snapshot = read_tree(&top, merge).unwrap();
    assert_eq!(snapshot.state("dir"), "d");
    assert_eq!(snapshot.state("dir/file"), git(&["rev-parse", "HEAD:dir/file"])[0]);
    assert_eq!(snapshot.state("tool"), format!("{}+x", git(&["rev-parse", "HEAD:tool"])[0]));
    assert_eq!(snapshot.state("absent"), "-");
    assert_eq!(snapshot.members["dir"], ["file".into()].into());
}
