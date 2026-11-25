//! The build script: sets `CCJIN_BUILD`, the id of this build (`src/build_id/build_id_at.rs` makes it). It never
//! fails the build: whatever it cannot read falls through to the next way of naming the build. git is read through
//! `git_build_inputs` (ccvcslib, and procio for the diff and the untracked files), cross-platform calls only, so the
//! script works on every OS the binary builds on.
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/build_id/build_id_at.rs"]
mod build_id_at;
#[path = "src/build_id/build_id_of.rs"]
mod build_id_of;
#[path = "src/build_id/files_bytes.rs"]
mod files_bytes;
#[path = "src/build_id/git_build_inputs.rs"]
mod git_build_inputs;
#[path = "src/build_id/source_dirs.rs"]
mod source_dirs;

use build_id_at::build_id_at;
use build_id_of::build_id_of;
use files_bytes::files_bytes;
use git_build_inputs::git_build_inputs;
use source_dirs::source_dirs;

fn main() {
    let root = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from).unwrap_or_default().join("../..");
    let packaged = std::env::var("CCJIN_BUILD_COMMIT").ok();
    println!("cargo:rustc-env=CCJIN_BUILD={}", build_id_at(&root, packaged.as_deref()));
    println!("cargo:rerun-if-env-changed=CCJIN_BUILD_COMMIT");
    println!("cargo:rerun-if-changed=build.rs");
    for path in watched(&root) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}

/// What a new id can come from: the sources, `Cargo.lock`, git's `HEAD` and the ref it names.
fn watched(root: &Path) -> Vec<PathBuf> {
    let mut paths = source_dirs(root);
    paths.push(root.join("Cargo.lock"));
    paths.extend(git_files(root));
    paths.retain(|path| path.exists());
    paths
}

/// `HEAD` and, when it names a branch, the branch's ref file and `packed-refs`. `.git` is a directory, or in a
/// linked work tree a file naming the git dir, whose `commondir` names where the refs are kept.
fn git_files(root: &Path) -> Vec<PathBuf> {
    let dot = root.join(".git");
    let git_dir = match fs::read_to_string(&dot) {
        Ok(text) => match text.trim().strip_prefix("gitdir:") {
            Some(dir) => root.join(dir.trim()),
            None => return Vec::new(),
        },
        Err(_) => dot,
    };
    let common = fs::read_to_string(git_dir.join("commondir")).map_or(git_dir.clone(), |dir| git_dir.join(dir.trim()));
    let head = git_dir.join("HEAD");
    let branch = fs::read_to_string(&head).ok().and_then(|text| Some(text.trim().strip_prefix("ref:")?.trim().to_owned()));
    let mut files = vec![head];
    if let Some(branch) = branch {
        files.extend([git_dir.join(&branch), common.join(&branch), common.join("packed-refs")]);
    }
    files
}
