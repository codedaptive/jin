//! `write_sealed_copy`: every entry git sees, as read for the before hash, written out into a new scratch folder
//! for a sealed run (spec s8).
//!
//! No sibling unit tests: it writes real files and runs git, so it is proved by the integration tests in
//! `tests/run_check`. Its pure part, `sealed_refusal`, has its own.

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use procio::Cmd;
use receipts::{CoverEntry, EntryContent};

use super::sealed_copy::SealedCopy;
use super::sealed_refusal::sealed_refusal;

/// Numbers the copies this process makes, so two sealed runs at once never share a folder.
static NEXT_COPY: AtomicU64 = AtomicU64::new(0);

/// Writes `entries` (files with their bytes and executable bit, links with their targets) into a new folder
/// `sealed-<pid>-<n>` under `scratch`, and returns it as a `SealedCopy`, which removes it when dropped. A list
/// `sealed_refusal` refuses is an error with its reason, and nothing is made.
///
/// The copy is then made a git work tree whose index lists exactly the copied paths, so the covered-code hash taken
/// after the run (from `git ls-files --cached --others --exclude-standard`) lists the same paths as the hash taken
/// before it, plus anything new the run wrote that is not ignored. Any failure after the folder is made removes it.
pub(crate) fn write_sealed_copy(entries: &[CoverEntry], scratch: &Path) -> Result<SealedCopy, String> {
    if let Some(reason) = sealed_refusal(entries) {
        return Err(reason);
    }
    let copy = SealedCopy { root: new_folder(scratch)? };
    for entry in entries {
        write_entry(&copy.root, entry)
            .map_err(|err| format!("could not write {} into the sealed copy: {err}", entry.path))?;
    }
    git(&copy.root, &["init", "-q"], Vec::new())?;
    if !entries.is_empty() {
        let paths = entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>().join("\0");
        // Each path is a file name, never a pattern: `[id].tsx` or `a*b` must name only themselves.
        let add = ["--literal-pathspecs", "add", "-f", "--pathspec-from-file=-", "--pathspec-file-nul"];
        git(&copy.root, &add, paths.into_bytes())?;
    }
    Ok(copy)
}

/// A folder under `scratch` that did not exist before this call: `create_dir` fails on an existing one, so a
/// leftover folder of the same name is skipped, never reused.
fn new_folder(scratch: &Path) -> Result<PathBuf, String> {
    let failed = |err: std::io::Error| format!("could not make the sealed copy under {}: {err}", scratch.display());
    fs::create_dir_all(scratch).map_err(failed)?;
    loop {
        let root = scratch.join(format!("sealed-{}-{}", process::id(), NEXT_COPY.fetch_add(1, Ordering::Relaxed)));
        match fs::create_dir(&root) {
            Ok(()) => return Ok(root),
            Err(err) if err.kind() == ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(failed(err)),
        }
    }
}

/// Writes one file or link at its path under `root`, making its parent folders. A file gets mode 0o755 when
/// executable, else 0o644. `sealed_refusal` has already refused any submodule, so one here writes nothing.
fn write_entry(root: &Path, entry: &CoverEntry) -> std::io::Result<()> {
    let path = root.join(&entry.path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match &entry.content {
        EntryContent::File { executable, bytes } => {
            fs::write(&path, bytes)?;
            fs::set_permissions(&path, fs::Permissions::from_mode(if *executable { 0o755 } else { 0o644 }))
        }
        EntryContent::Link { target } => symlink(target, &path),
        EntryContent::Submodule { .. } => Ok(()),
    }
}

/// Runs `git -c core.autocrlf=false <args>` in `root` with `stdin`, clear of the variables that would point git at
/// another repository or change how it reads pathspecs. A spawn error or a non-zero exit is an error with git's
/// stderr.
fn git(root: &Path, args: &[&str], stdin: Vec<u8>) -> Result<(), String> {
    let cmd = Cmd {
        args: ["-c", "core.autocrlf=false"].iter().chain(args).map(Into::into).collect(),
        cwd: Some(root.to_path_buf()),
        env_remove: ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_LITERAL_PATHSPECS"].map(Into::into).to_vec(),
        stdin,
        ..Cmd::new("git")
    };
    match procio::run(&cmd) {
        Ok(output) if output.code == Some(0) => Ok(()),
        Ok(output) => {
            Err(format!("could not make the sealed copy: {}", String::from_utf8_lossy(&output.stderr).trim()))
        }
        Err(err) => Err(format!("could not make the sealed copy: {err}")),
    }
}
