use std::fs;
use std::path::Path;

use super::{git, write};

/// A new repository at `repo` with `files` committed.
pub(crate) fn repo_with(repo: &Path, files: &[(&str, &str)]) {
    fs::create_dir_all(repo).unwrap();
    git(repo, &["init"]);
    for (path, text) in files {
        write(repo, path, text);
    }
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "initial"]);
}
