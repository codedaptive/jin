use crate::git_own_repository::git_own_repository;
use crate::{GitVcs, OwnRepository, Vcs};
use crate::test_temp_dir::TempDir;
use std::fs;

macro_rules! pointer_case {
    ($name:ident, $text:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let dir = TempDir::new(stringify!($name));
            fs::write(dir.join(".git"), $text).unwrap();
            assert_eq!(git_own_repository(&dir.path), $expected);
        }
    };
}

#[test]
fn dot_git_folder_is_embedded() {
    let dir = TempDir::new("own-repository-folder");
    fs::create_dir(dir.join(".git")).unwrap();
    assert_eq!(git_own_repository(&dir.path), OwnRepository::Embedded);
}

#[test]
fn missing_dot_git_is_none() {
    let dir = TempDir::new("own-repository-missing");
    assert_eq!(git_own_repository(&dir.path), OwnRepository::None);
}

pointer_case!(submodule_pointer_is_embedded, "gitdir: ../.git/modules/sub\n", OwnRepository::Embedded);
pointer_case!(worktree_pointer_is_other_working_copy, "gitdir: /r/.git/worktrees/wt\n", OwnRepository::OtherWorkingCopy);
pointer_case!(windows_submodule_worktree_is_other_working_copy, "gitdir: C:\\r\\.git\\modules\\common\\worktrees\\f\n", OwnRepository::OtherWorkingCopy);
pointer_case!(pointer_without_gitdir_line_is_embedded, "nothing\n", OwnRepository::Embedded);
pointer_case!(non_utf8_bytes_on_another_line_still_find_worktree, b"\xff\xfe junk\ngitdir: /r/.git/worktrees/wt\n", OwnRepository::OtherWorkingCopy);
pointer_case!(non_utf8_bytes_inside_target_still_parse, b"gitdir: /r/.git/worktrees/\xff\n", OwnRepository::OtherWorkingCopy);
pointer_case!(newline_crossing_finds_worktree, "gitdir:\n/r/.git/worktrees/wt\n", OwnRepository::OtherWorkingCopy);
pointer_case!(worktrees_without_following_separator_is_embedded, "gitdir: /r/.git/worktrees\n", OwnRepository::Embedded);
pointer_case!(worktrees_with_trailing_separator_is_other_working_copy, "gitdir: /r/.git/worktrees/\n", OwnRepository::OtherWorkingCopy);
pointer_case!(dot_git_must_be_a_full_segment, "gitdir: /r/x.git/worktrees/a\n", OwnRepository::Embedded);
pointer_case!(module_name_must_not_be_empty, "gitdir: /r/.git/modules//worktrees/a\n", OwnRepository::Embedded);
pointer_case!(dot_git_at_start_matches, "gitdir: .git/worktrees/a\n", OwnRepository::OtherWorkingCopy);
pointer_case!(only_one_module_segment_is_allowed, "gitdir: /r/.git/modules/a/b/worktrees/x\n", OwnRepository::Embedded);
pointer_case!(one_module_segment_matches, "gitdir: /r/.git/modules/m/worktrees/a\n", OwnRepository::OtherWorkingCopy);

#[cfg(unix)]
#[test]
fn symlink_to_neither_file_nor_folder_is_none() {
    let dir = TempDir::new("own-repository-device");
    std::os::unix::fs::symlink("/dev/null", dir.join(".git")).unwrap();
    assert_eq!(git_own_repository(&dir.path), OwnRepository::None);
}

#[cfg(unix)]
#[test]
fn dangling_symlink_is_none() {
    let dir = TempDir::new("own-repository-dangling");
    std::os::unix::fs::symlink(dir.join("missing"), dir.join(".git")).unwrap();
    assert_eq!(git_own_repository(&dir.path), OwnRepository::None);
}

#[cfg(unix)]
#[test]
fn symlink_to_folder_is_followed() {
    let dir = TempDir::new("own-repository-symlink-folder");
    fs::create_dir(dir.join("actual")).unwrap();
    std::os::unix::fs::symlink(dir.join("actual"), dir.join(".git")).unwrap();
    assert_eq!(git_own_repository(&dir.path), OwnRepository::Embedded);
}

#[cfg(unix)]
#[test]
fn symlink_to_pointer_is_followed() {
    let dir = TempDir::new("own-repository-symlink-pointer");
    fs::write(dir.join("actual"), "gitdir: /r/.git/worktrees/wt\n").unwrap();
    std::os::unix::fs::symlink(dir.join("actual"), dir.join(".git")).unwrap();
    assert_eq!(git_own_repository(&dir.path), OwnRepository::OtherWorkingCopy);
}

#[test]
fn git_vcs_answers_own_repository_through_trait() {
    let dir = TempDir::new("own-repository-trait");
    fs::create_dir(dir.join(".git")).unwrap();
    assert_eq!(GitVcs::default().own_repository(&dir.path), Ok(OwnRepository::Embedded));
}

#[cfg(unix)]
#[test]
fn unreadable_pointer_is_embedded() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("own-repository-unreadable");
    let dot_git = dir.join(".git");
    fs::write(&dot_git, "gitdir: /r/.git/worktrees/wt\n").unwrap();
    fs::set_permissions(&dot_git, fs::Permissions::from_mode(0o000)).unwrap();
    let answer = git_own_repository(&dir.path);
    fs::set_permissions(&dot_git, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(answer, OwnRepository::Embedded);
}
