use receipts::{check_cover_paths, commit_entries};
use tempfile::tempdir;
use crate::git_support::{check, commit, git, write};

const CHECK: &str = "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\ncovers = [\"src/*.rs\"]\n";

fn commit_case(under: Option<&str>, expected: &[&str]) {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init"]);
    for path in [
        "README", "src/a.rs", "src/b.rs", "src/sub/c.rs", "crates/x/src/lib.rs",
        "crates/x/src/deep/m.rs", "crates/x/tests/t.rs", "crates/y/src/lib.rs",
        "validation/tensile/unit/r.json", ".tensile/index.json",
    ] {
        write(repo, path, "content\n");
    }
    write(repo, "tensile.toml", CHECK);
    commit(repo, "tree");
    let paths = match under {
        Some(item) => Some(vec![item.to_string()]),
        None => check_cover_paths(&check(CHECK), &[]),
    };
    let entries = commit_entries(repo, &git(repo, &["rev-parse", "HEAD"]), paths.as_deref()).unwrap();
    let actual: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    assert_eq!(actual, expected);
}

macro_rules! commit_rows {
    ($($name:ident: $under:expr => [$($expected:expr),* $(,)?];)*) => {
        $(#[test] fn $name() { commit_case($under, &[$($expected),*]); })*
    };
}

commit_rows! {
    commit_files: Some("src/*.rs") => ["src/a.rs", "src/b.rs"];
    commit_folders: Some("crates/*/src") => [
        "crates/x/src/deep/m.rs", "crates/x/src/lib.rs", "crates/y/src/lib.rs"
    ];
    commit_no_match: Some("nope/*.rs") => [];
    commit_plain_path: Some("src") => ["src/a.rs", "src/b.rs", "src/sub/c.rs"];
    commit_star: Some("*") => [
        "README", "crates/x/src/deep/m.rs", "crates/x/src/lib.rs", "crates/x/tests/t.rs",
        "crates/y/src/lib.rs", "src/a.rs", "src/b.rs", "src/sub/c.rs", "tensile.toml"
    ];
    commit_check_listing: None => ["src/a.rs", "src/b.rs"];
}
