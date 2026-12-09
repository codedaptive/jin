use std::fs;

use super::{git, new_repo, World};

#[test]
#[ignore = "acceptance: make accept"]
fn the_repo_has_one_commit_a_lockfile_and_an_empty_receipts_folder() {
    let w = World::new();
    let repo = new_repo(&w, "r", &[("src/lib.rs", "pub fn one() -> u32 { 1 }\n")]);
    assert_eq!(repo, w.root.join("r"));
    assert_eq!(git(&w, &repo, &["rev-list", "--count", "HEAD"]), "1\n");
    assert_eq!(git(&w, &repo, &["status", "--porcelain"]), "");
    assert!(repo.join("Cargo.lock").is_file());
    assert!(fs::read_to_string(repo.join("Cargo.toml")).unwrap().contains("[workspace]"));
    assert_eq!(fs::read_to_string(repo.join(".gitattributes")).unwrap(), "validation/jin/** -diff merge=binary\n");
    let receipts = repo.join("validation/jin");
    assert_eq!(fs::read_dir(&receipts).unwrap().count(), 0);
    assert!(git(&w, &repo, &["ls-files"]).lines().any(|l| l == "src/lib.rs"));
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_given_manifest_is_kept() {
    let w = World::new();
    let manifest = "[package]\nname = \"other\"\nversion = \"0.2.0\"\nedition = \"2021\"\n\n[workspace]\n";
    let repo = new_repo(&w, "r", &[("Cargo.toml", manifest), ("src/lib.rs", "")]);
    assert_eq!(fs::read_to_string(repo.join("Cargo.toml")).unwrap(), manifest);
}
