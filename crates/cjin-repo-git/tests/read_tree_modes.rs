// codechi:test zit
use cjin_repo_git::{git_lines, read_tree};

#[test]
fn read_tree_gives_links_at_and_gitlinks_slash() {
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
    std::fs::write(top.join("file"), "hello\n").unwrap();
    let blob = git(&["hash-object", "-w", "file"]).remove(0);
    assert_eq!(blob, "ce013625030ba8dba906f756967f9e9ca394464a");
    let id = "0123456789012345678901234567890123456789";
    git(&["update-index", "--add", "--cacheinfo", &format!("120000,{blob},link")]);
    git(&["update-index", "--add", "--cacheinfo", &format!("160000,{id},sub")]);
    let tree = git(&["write-tree"]).remove(0);
    let commit = git(&["commit-tree", &tree, "-m", "m"]).remove(0);
    git(&["update-ref", "HEAD", &commit]);

    let tree = read_tree(&top, &commit).unwrap();
    assert_eq!(tree.state("link"), format!("{blob}@"));
    assert_eq!(tree.state("sub"), format!("{id}/"));
}
