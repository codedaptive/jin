use tempfile::tempdir;

use crate::test_repo::{git, repo_with, write};
use crate::CommitReader;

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
