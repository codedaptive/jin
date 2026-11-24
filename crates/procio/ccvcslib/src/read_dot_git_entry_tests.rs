use crate::dot_git_entry::DotGitEntry;
use crate::read_dot_git_entry::read_dot_git_entry;
use crate::test_temp_dir::TempDir;
use std::fs;

#[test]
fn directory_is_a_folder() {
    let dir = TempDir::new("dot-git-folder");
    fs::create_dir(dir.join(".git")).unwrap();
    assert_eq!(read_dot_git_entry(&dir.path), DotGitEntry::Folder);
}

#[test]
fn utf8_file_is_pointer_with_text_untouched() {
    let dir = TempDir::new("dot-git-pointer");
    fs::write(dir.join(".git"), "  gitdir: ../repo  \nsecond line\n").unwrap();
    assert_eq!(
        read_dot_git_entry(&dir.path),
        DotGitEntry::Pointer("  gitdir: ../repo  \nsecond line\n".into())
    );
}

#[test]
fn non_utf8_file_is_pointer_with_replacement_characters() {
    let dir = TempDir::new("dot-git-non-utf8");
    fs::write(dir.join(".git"), b"gitdir: \xff\n").unwrap();
    assert_eq!(
        read_dot_git_entry(&dir.path),
        DotGitEntry::Pointer("gitdir: \u{FFFD}\n".into())
    );
}

#[test]
fn non_utf8_truncated_sequence_has_one_replacement_character() {
    let dir = TempDir::new("dot-git-non-utf8-truncated");
    fs::write(dir.join(".git"), b"gitdir: a\xe2\x82b\n").unwrap();
    assert_eq!(
        read_dot_git_entry(&dir.path),
        DotGitEntry::Pointer("gitdir: a\u{FFFD}b\n".into())
    );
}

#[test]
fn missing_entry_is_absent() {
    let dir = TempDir::new("dot-git-missing");
    assert_eq!(read_dot_git_entry(&dir.path), DotGitEntry::Absent);
}

#[cfg(unix)]
#[test]
fn unreadable_file_is_absent() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("dot-git-unreadable");
    let dot_git = dir.join(".git");
    fs::write(&dot_git, "gitdir: /r/.git/worktrees/wt\n").unwrap();
    fs::set_permissions(&dot_git, fs::Permissions::from_mode(0o000)).unwrap();
    let entry = read_dot_git_entry(&dir.path);
    fs::set_permissions(&dot_git, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(entry, DotGitEntry::Absent);
}
