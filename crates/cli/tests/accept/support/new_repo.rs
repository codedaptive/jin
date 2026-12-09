use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{cmd_env, git, write_file, World};

/// A package with no dependencies; the empty [workspace] table keeps it from joining any workspace above it.
const MANIFEST: &str = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n";

/// Makes the git repository `w.root/<name>` with one commit, "base", on main: Cargo.toml (MANIFEST unless `files`
/// has one), a .gitignore for target/ and out/, the .gitattributes line `ccjin init` writes (receipts kept out of
/// diffs and text merges), then
/// `files`, and a Cargo.lock from the real cargo offline. validation/jin/ is made and left empty: any other file
/// there is not a receipt, which leaves its check unproven.
pub fn new_repo(w: &World, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let repo = w.root.join(name);
    if !files.iter().any(|(rel, _)| *rel == "Cargo.toml") {
        write_file(&repo, "Cargo.toml", MANIFEST);
    }
    write_file(&repo, ".gitignore", "target/\nout/\n");
    write_file(&repo, ".gitattributes", "validation/jin/** -diff merge=binary\n");
    for (rel, text) in files {
        write_file(&repo, rel, text);
    }
    let receipts = repo.join("validation/jin");
    fs::create_dir_all(&receipts).unwrap_or_else(|e| panic!("make {}: {e}", receipts.display()));
    generate_lockfile(w, &repo);
    git(w, &repo, &["init", "-b", "main"]);
    git(w, &repo, &["config", "user.name", "ccjin accept"]);
    git(w, &repo, &["config", "user.email", "accept@ccjin.invalid"]);
    git(w, &repo, &["config", "commit.gpgsign", "false"]);
    git(w, &repo, &["add", "-A"]);
    git(w, &repo, &["commit", "-q", "-m", "base"]);
    repo
}

fn generate_lockfile(w: &World, repo: &Path) {
    let mut cmd = Command::new(env!("CARGO"));
    cmd.args(["generate-lockfile", "--offline"]).current_dir(repo);
    cmd_env(w, &mut cmd);
    let out = cmd.output().unwrap_or_else(|e| panic!("start cargo generate-lockfile: {e}"));
    if !out.status.success() {
        panic!("cargo generate-lockfile exited {:?}: {}", out.status.code(), String::from_utf8_lossy(&out.stderr));
    }
}
