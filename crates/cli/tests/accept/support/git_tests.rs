use std::fs;

use super::{git, World};

#[test]
#[ignore = "acceptance: make accept"]
fn git_runs_in_the_folder_and_returns_stdout() {
    let w = World::new();
    let repo = w.root.join("r");
    fs::create_dir_all(&repo).unwrap();
    git(&w, &repo, &["init", "-b", "main"]);
    assert_eq!(git(&w, &repo, &["rev-parse", "--is-inside-work-tree"]), "true\n");
}

#[test]
#[ignore = "acceptance: make accept"]
#[should_panic(expected = "git rev-parse")]
fn a_failing_git_panics() {
    let w = World::new();
    git(&w, &w.root, &["rev-parse", "HEAD"]);
}
