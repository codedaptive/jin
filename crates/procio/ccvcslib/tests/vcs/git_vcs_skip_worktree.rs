//! `GitVcs::files` against skip-worktree entries in real git, and `dirty_paths` for a rename across folders. `files`
//! lists with `ls-files -s -t` and leaves out a skip-worktree entry whose file is missing under the folder asked
//! about, as the fork's `collectGitFiles` does (4fdda779 src/extraction/index.ts:1338-1344, :1414): a sparse checkout
//! lists files it left off disk, while `update-index --skip-worktree` marks files that are still there. A gitlink is
//! a nested repository whatever its tag. Each fixture starts from `init_repo` (README.md and src/deep/sub/leaf.ts
//! committed); expected lists are written out by hand.

use crate::test_repo::{git, init_repo, TempDir};
use ccvcslib::{GitVcs, Vcs};

use crate::git_fixture::{commit_all, git_out};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn tracked(dir: &std::path::Path) -> Vec<String> {
    GitVcs::default().files(dir).expect("files").tracked
}

#[test]
fn a_skip_worktree_file_still_on_disk_is_tracked() {
    let tmp = TempDir::new("vcs-skip-present");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["update-index", "--skip-worktree", "README.md"]);
    assert!(git_out(&repo, &["ls-files", "-t", "README.md"]).starts_with("S "), "git tags it skip-worktree");
    assert_eq!(tracked(&repo), strings(&["README.md", "src/deep/sub/leaf.ts"]));
}

#[test]
fn a_skip_worktree_file_missing_from_disk_is_left_out() {
    let tmp = TempDir::new("vcs-skip-missing");
    let repo = init_repo(&tmp.join("repo"));
    git(&repo, &["update-index", "--skip-worktree", "README.md"]);
    std::fs::remove_file(repo.join("README.md")).unwrap();
    assert_eq!(git_out(&repo, &["ls-files", "README.md"]), "README.md", "git still lists it");
    assert_eq!(tracked(&repo), strings(&["src/deep/sub/leaf.ts"]));
}

#[test]
fn a_sparse_checkout_leaves_out_the_files_outside_its_cone() {
    let tmp = TempDir::new("vcs-skip-sparse");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::create_dir_all(repo.join("sub")).unwrap();
    std::fs::write(repo.join("sub/a.txt"), "a\n").unwrap();
    std::fs::create_dir_all(repo.join("other")).unwrap();
    std::fs::write(repo.join("other/b.txt"), "b\n").unwrap();
    commit_all(&repo, "two folders");
    git(&repo, &["sparse-checkout", "set", "sub"]);
    assert!(!repo.join("other/b.txt").exists() && !repo.join("src").exists(), "the cone left them off disk");
    // Cone mode keeps the files at the top level.
    assert_eq!(tracked(&repo), strings(&["README.md", "sub/a.txt"]));
}

#[test]
fn asked_from_a_subfolder_the_on_disk_check_is_relative_to_that_folder() {
    let tmp = TempDir::new("vcs-skip-subfolder");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join("src/kept.ts"), "k\n").unwrap();
    commit_all(&repo, "kept");
    git(&repo, &["update-index", "--skip-worktree", "src/kept.ts", "src/deep/sub/leaf.ts"]);
    std::fs::remove_file(repo.join("src/deep/sub/leaf.ts")).unwrap();
    // `kept.ts` is listed relative to src/; it exists at src/kept.ts and not at the top, so a check against the
    // working-copy root would drop it.
    assert!(!repo.join("kept.ts").exists());
    assert_eq!(tracked(&repo.join("src")), strings(&["kept.ts"]));
}

#[test]
fn a_skip_worktree_gitlink_with_no_checkout_is_still_nested() {
    let tmp = TempDir::new("vcs-skip-gitlink");
    let repo = init_repo(&tmp.join("repo"));
    let commit = git_out(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{commit},vendor/lib")]);
    git(&repo, &["update-index", "--skip-worktree", "vendor/lib"]);
    assert!(!repo.join("vendor/lib").exists());
    assert!(git_out(&repo, &["ls-files", "-s", "-t", "vendor/lib"]).starts_with("S 160000 "));
    let files = GitVcs::default().files(&repo).expect("files");
    assert_eq!(files.nested, strings(&["vendor/lib"]));
    assert_eq!(files.tracked, strings(&["README.md", "src/deep/sub/leaf.ts"]));
    assert_eq!(GitVcs::default().nested_repositories(&repo), Ok(strings(&["vendor/lib"])));
}

#[test]
fn a_staged_rename_across_folders_asked_from_the_new_folder_gives_the_new_path_only() {
    let tmp = TempDir::new("vcs-rename-across");
    let repo = init_repo(&tmp.join("repo"));
    std::fs::write(repo.join("top.txt"), "t\n").unwrap();
    std::fs::create_dir_all(repo.join("sub")).unwrap();
    std::fs::write(repo.join("sub/stay.txt"), "s\n").unwrap();
    commit_all(&repo, "top");
    git(&repo, &["mv", "top.txt", "sub/moved.txt"]);
    assert_eq!(GitVcs::default().dirty_paths(&repo.join("sub")), Ok(strings(&["moved.txt"])));
}
