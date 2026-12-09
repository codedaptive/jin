use std::fs;

use ccvcslib::RevisionEntryKind;
use checks::CheckFile;
use tempfile::tempdir;

use super::{commit_check_files, CommitFilesError};
use crate::test_repo::{git, repo_with, write};

#[test]
fn commit_check_files_reads_each_commit() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    repo_with(repo, &[("README", "none here\n")]);
    let first = git(repo, &["rev-parse", "HEAD"]);
    write(repo, "jin.toml", "top\n");
    write(repo, "b/jin.toml", "b\n");
    write(repo, "a/deep/jin.toml", "deep\n");
    write(repo, "myjin.toml", "not a check file\n");
    write(repo, "c/jin.toml/x", "a folder named jin.toml\n");
    fs::create_dir_all(repo.join("z")).unwrap();
    fs::write(repo.join("z/jin.toml"), b"id = \"\xff\"\n").unwrap();
    git(repo, &["add", "--all"]);
    // A gitlink whose path ends `jin.toml`: listed, never a check file.
    git(repo, &["update-index", "--add", "--cacheinfo", &format!("160000,{first},sub/jin.toml")]);
    git(repo, &["commit", "-m", "check files"]);
    let second = git(repo, &["rev-parse", "HEAD"]);

    let file = |path: &str, text: &str| CheckFile { path: path.into(), text: text.into() };
    let rows: [(&str, &str, Vec<&str>, Vec<CheckFile>); 2] = [
        ("HEAD~1", &first, vec!["README"], vec![]),
        (
            "HEAD",
            &second,
            vec![
                "README",
                "a/deep/jin.toml",
                "b/jin.toml",
                "c/jin.toml/x",
                "jin.toml",
                "myjin.toml",
                "sub/jin.toml",
                "z/jin.toml",
            ],
            vec![
                file("a/deep/jin.toml", "deep\n"),
                file("b/jin.toml", "b\n"),
                file("jin.toml", "top\n"),
                file("z/jin.toml", "id = \"\u{FFFD}\"\n"),
            ],
        ),
    ];
    for (rev, commit, listed, check_files) in rows {
        let read = commit_check_files(repo, rev).unwrap();
        assert_eq!(read.commit, commit, "{rev}");
        let mut paths: Vec<&str> = read.listed.iter().map(|entry| entry.path.as_str()).collect();
        paths.sort_unstable();
        assert_eq!(paths, listed, "{rev}");
        assert_eq!(read.check_files, check_files, "{rev}");
    }

    let head = commit_check_files(repo, "HEAD").unwrap();
    let gitlink = head.listed.iter().find(|entry| entry.path == "sub/jin.toml").unwrap();
    assert_eq!(gitlink.kind(), RevisionEntryKind::NestedRepository);
    assert_eq!(gitlink.id, first);
    assert_eq!(commit_check_files(repo, "nope"), Err(CommitFilesError::NoSuchCommit("nope".into())));
}
