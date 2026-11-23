use std::fs;

use tempfile::tempdir;

use super::{key_path_allowed, SigningKeyError};

#[test]
fn key_path_allowed_checks_working_copy_ancestors() {
    let temp = tempdir().unwrap();
    let git = temp.path().join("git-repo");
    let jj = temp.path().join("jj-repo");
    let worktree = temp.path().join("worktree");
    fs::create_dir_all(git.join(".git")).unwrap();
    fs::create_dir_all(git.join("a/b")).unwrap();
    fs::create_dir_all(jj.join(".jj")).unwrap();
    fs::create_dir_all(jj.join("a/b")).unwrap();
    fs::create_dir(&worktree).unwrap();
    fs::write(worktree.join(".git"), "gitdir: elsewhere\n").unwrap();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let rows = [
        ("git root", git.join("signing.key"), Some(&git)),
        ("git subfolder", git.join("a/b/signing.key"), Some(&git)),
        ("jj root", jj.join("signing.key"), Some(&jj)),
        ("jj subfolder", jj.join("a/b/signing.key"), Some(&jj)),
        ("git worktree", worktree.join("signing.key"), Some(&worktree)),
        ("outside", outside.join("signing.key"), None),
    ];
    for (case, path, working_copy) in rows {
        let expected = working_copy.map_or(Ok(()), |working_copy| {
            Err(SigningKeyError::InsideWorkingCopy { path: path.clone(), working_copy: working_copy.clone() })
        });
        assert_eq!(key_path_allowed(&path), expected, "{case}");
    }
}
