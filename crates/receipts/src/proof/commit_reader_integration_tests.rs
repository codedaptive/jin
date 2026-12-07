use checks::RepoReader;
use tempfile::tempdir;

use crate::test_repo::{git, repo_with, write};
use crate::{CommitReader, EntriesError};

struct Row {
    name: &'static str,
    commit: String,
    expected: Vec<String>,
}

#[test]
fn commit_reader_new_resolves_a_package_cover_at_its_commit() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let check_text = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = \"package\"\n";
    repo_with(
        repo,
        &[
            ("Cargo.lock", "lock\n"),
            ("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\ncore = { path = \"../core\" }\n"),
            ("app/src/main.rs", "fn main() {}\n"),
            ("app/jin.toml", check_text),
            ("core/Cargo.toml", "[package]\nname = \"core\"\n"),
            ("core/src/lib.rs", "pub fn core() {}\n"),
            ("README.md", "readme\n"),
            ("other/notes.txt", "notes\n"),
        ],
    );
    let first = git(repo, &["rev-parse", "HEAD"]);
    write(repo, "app/Cargo.toml", "[package]\nname = \"app\"\n");
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "remove path dependency"]);
    let second = git(repo, &["rev-parse", "HEAD"]);

    let files = [checks::CheckFile { path: "app/jin.toml".into(), text: check_text.into() }];
    let read = checks::read_checks(&files, &|_| true);
    let check = &read.checks[0];
    let rows = [
        Row { name: "with dependency", commit: first, expected: vec!["Cargo.lock".into(), "app".into(), "core".into()] },
        Row { name: "without dependency", commit: second, expected: vec!["Cargo.lock".into(), "app".into()] },
    ];
    for row in rows {
        let reader = CommitReader::new(repo, &row.commit).unwrap();
        assert_eq!(checks::package_cover(check, &reader).unwrap(), row.expected, "{}", row.name);
    }
}

#[test]
fn commit_reader_read_file_reads_files_and_refuses_links() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    repo_with(repo, &[("file", "file contents\n")]);
    write(repo, "target-text", "file");
    let target_id = git(repo, &["hash-object", "-w", "target-text"]);
    git(repo, &["update-index", "--add", "--cacheinfo", &format!("120000,{target_id},link")]);
    git(repo, &["commit", "-m", "link"]);
    let head = git(repo, &["rev-parse", "HEAD"]);
    let reader = CommitReader::new(repo, &head).unwrap();
    type ReadRow = (&'static str, Result<Vec<u8>, String>);
    let rows: [ReadRow; 2] = [
        ("file", Ok(b"file contents\n".to_vec())),
        ("link", Err("link is not a file".into())),
    ];
    for (path, expected) in rows {
        assert_eq!(reader.read_file(path), expected, "{path}");
    }
}

#[test]
fn commit_reader_new_refuses_a_name() {
    let dir = tempdir().unwrap();
    repo_with(dir.path(), &[("file", "contents\n")]);
    assert!(matches!(CommitReader::new(dir.path(), "HEAD"), Err(EntriesError::Git(_))));
}
