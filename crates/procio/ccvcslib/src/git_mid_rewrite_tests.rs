use crate::git_mid_rewrite::git_mid_rewrite;
use crate::{GitVcs, Vcs};
use crate::test_temp_dir::TempDir;
use std::fs;

#[test]
fn no_dot_git_is_not_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-no-git");
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn git_folder_without_locks_is_not_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-no-lock");
    fs::create_dir(dir.join(".git")).unwrap();
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn index_lock_in_git_folder_is_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-index-lock");
    fs::create_dir(dir.join(".git")).unwrap();
    fs::write(dir.join(".git/index.lock"), "").unwrap();
    assert!(git_mid_rewrite(&dir.path));
}

#[test]
fn head_lock_alone_in_git_folder_is_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-head-lock");
    fs::create_dir(dir.join(".git")).unwrap();
    fs::write(dir.join(".git/HEAD.lock"), "").unwrap();
    assert!(git_mid_rewrite(&dir.path));
}

#[test]
fn absolute_pointer_to_folder_without_locks_is_not_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-absolute-unlocked");
    let target = dir.join("gitdir");
    fs::create_dir(&target).unwrap();
    fs::write(dir.join(".git"), format!("gitdir: {}\n", target.display())).unwrap();
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn absolute_pointer_to_folder_with_index_lock_is_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-absolute-locked");
    let target = dir.join("gitdir");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("index.lock"), "").unwrap();
    fs::write(dir.join(".git"), format!("gitdir: {}\n", target.display())).unwrap();
    assert!(git_mid_rewrite(&dir.path));
}

#[test]
fn relative_pointer_to_folder_with_index_lock_is_mid_rewrite() {
    let base = TempDir::new("mid-rewrite-relative");
    let worktree = base.join("wt");
    let target = base.join("main/.git/worktrees/wt");
    fs::create_dir(&worktree).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("index.lock"), "").unwrap();
    fs::write(worktree.join(".git"), "gitdir: ../main/.git/worktrees/wt\n").unwrap();
    assert!(git_mid_rewrite(&worktree));
}

#[test]
fn blank_gitdir_line_then_absolute_target_with_lock_is_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-blank-absolute");
    let target = dir.join("gitdir");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("index.lock"), "").unwrap();
    fs::write(dir.join(".git"), format!("gitdir:\n{}\n", target.display())).unwrap();
    assert!(git_mid_rewrite(&dir.path));
}

#[test]
fn blank_gitdir_line_then_relative_target_with_lock_is_mid_rewrite() {
    let base = TempDir::new("mid-rewrite-blank-relative");
    let worktree = base.join("wt");
    let target = base.join("main/.git/worktrees/wt");
    fs::create_dir(&worktree).unwrap();
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("index.lock"), "").unwrap();
    fs::write(worktree.join(".git"), "gitdir:\n../main/.git/worktrees/wt\n").unwrap();
    assert!(git_mid_rewrite(&worktree));
}

#[test]
fn whitespace_only_pointer_does_not_check_worktree_lock() {
    let dir = TempDir::new("mid-rewrite-empty-pointer");
    fs::write(dir.join(".git"), "gitdir:   \n").unwrap();
    fs::write(dir.join("index.lock"), "").unwrap();
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn pointer_without_gitdir_line_is_not_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-no-gitdir");
    fs::write(dir.join(".git"), "not-gitdir: elsewhere\n").unwrap();
    fs::write(dir.join("index.lock"), "").unwrap();
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn pointer_to_missing_folder_is_not_mid_rewrite() {
    let dir = TempDir::new("mid-rewrite-missing-target");
    fs::write(dir.join(".git"), "gitdir: missing\n").unwrap();
    fs::write(dir.join("index.lock"), "").unwrap();
    assert!(!git_mid_rewrite(&dir.path));
}

#[test]
fn git_vcs_reports_locked_git_folder_through_trait() {
    let dir = TempDir::new("mid-rewrite-vcs-locked");
    fs::create_dir(dir.join(".git")).unwrap();
    fs::write(dir.join(".git/index.lock"), "").unwrap();
    assert_eq!(GitVcs::default().mid_rewrite(&dir.path), Ok(true));
}

#[test]
fn git_vcs_reports_no_git_through_trait() {
    let dir = TempDir::new("mid-rewrite-vcs-no-git");
    assert_eq!(GitVcs::default().mid_rewrite(&dir.path), Ok(false));
}
