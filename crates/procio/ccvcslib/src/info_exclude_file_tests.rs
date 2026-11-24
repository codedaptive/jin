use crate::dot_git_entry::DotGitEntry;
use crate::info_exclude_file::info_exclude_file;
use std::path::{Path, PathBuf};

#[test]
fn folder_uses_dot_git_info_exclude() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Folder),
        Some(PathBuf::from("/r/wt/.git/info/exclude"))
    );
}

#[test]
fn relative_pointer_is_joined_without_normalization() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("gitdir: ../repo/.git/worktrees/wt\n".into())),
        Some(PathBuf::from("/r/wt/../repo/.git/worktrees/wt/info/exclude"))
    );
}

#[test]
fn absolute_pointer_replaces_working_copy_directory() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("gitdir: /r/.git/worktrees/a".into())),
        Some(PathBuf::from("/r/.git/worktrees/a/info/exclude"))
    );
}

#[test]
fn later_gitdir_line_is_found_and_target_is_trimmed() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("x\ngitdir:../m  \n".into())),
        Some(PathBuf::from("/r/wt/../m/info/exclude"))
    );
}

#[test]
fn first_matching_line_wins() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("gitdir: first\ngitdir: second\n".into())),
        Some(PathBuf::from("/r/wt/first/info/exclude"))
    );
}

#[test]
fn blank_first_target_takes_the_next_gitdir_line() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("gitdir:   \ngitdir: later\n".into())),
        Some(PathBuf::from("/r/wt/gitdir: later/info/exclude"))
    );
}

#[test]
fn pointer_target_can_start_on_the_next_line() {
    assert_eq!(
        info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("gitdir:\n../m\n".into())),
        Some(PathBuf::from("/r/wt/../m/info/exclude"))
    );
}

#[test]
fn missing_gitdir_line_is_none() {
    assert_eq!(info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer("nothing".into())), None);
}

#[test]
fn leading_space_prevents_a_gitdir_line_match() {
    assert_eq!(info_exclude_file(Path::new("/r/wt"), DotGitEntry::Pointer(" gitdir: x".into())), None);
}

#[test]
fn absent_entry_has_no_exclude_file() {
    assert_eq!(info_exclude_file(Path::new("/r/wt"), DotGitEntry::Absent), None);
}
