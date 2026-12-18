#[cfg(test)]
mod absent_untracked_tests;
mod left_out_read;
pub use left_out_read::left_out_read;
mod protected;
mod protected_only;
pub mod session;
mod settled;
pub use protected::PROTECTED;
pub use protected_only::protected_only;
pub use settled::{settled, COMPILER_ENV};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
/// A worktree path (relative, `/`-separated); its hash is its `path_state`.
pub const WT: &str = "wt";
/// A worktree path only looked at (stat, access): its hash is whether it exists and as what (`f`, `d` or `-`).
pub const STAT: &str = "stat";
/// An absolute path outside the tree, hashed by size and modification time. It makes a result stale only when
/// `jin.toml` declares it under `outside`.
pub const OUT: &str = "out";
/// The original executable behind a traced copy, by absolute path and file contents. It never makes a result stale.
pub const PROGRAM: &str = "program";
/// A worktree folder's member names; its hash is `list_state`.
pub const LIST: &str = "list";
/// An environment variable from `caller_env`; its hash is the value.
pub const ENV: &str = "env";
/// A group of rows stored once (`group_row`); its hash is the digest of its members' hashes.
pub const GROUP: &str = "group";
/// The code of a node a test above the zones reached without Ting saying it went through the node's interface (ruling
/// 8): its name is the node's id, its hash the node's code hash when the test ran. The procedure judges it; it is no
/// file and the evaluator never reads it.
pub const NODE: &str = "node";
/// A worktree file Ting said reaches the test when it ran, at its path state then. Jin claimed it; the tracer did not
/// see it read. The procedure judges it; the evaluator never reads it.
pub const CLAIM: &str = "ting";
/// A declaration: the platform, or a test file's isolation. Rows stored by earlier versions also hold a tool's
/// version (`version:<command>`) or a Python environment (`python:<runner>`); those never change.
pub const DECL: &str = "decl";

/// A row: its kind, its path or name, and the hash it had when the test ran.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Row {
    pub kind: String,
    pub name: String,
    pub hash: String,
}

impl Row {
    /// The isolation policy is a proof input because it changes fixture and process lifetime.
    pub fn isolation(file: &str, separate: &BTreeSet<String>, candidate: bool) -> Self {
        let prefix = if candidate { "candidate" } else { "isolation" };
        Self::new(DECL, format!("{prefix}:{file}"), if separate.contains(file) { "case" } else { "file" })
    }

    /// Remember divergence without invalidating the union that first proved it.
    pub fn candidate(&self) -> Option<&str> {
        self.name.strip_prefix("candidate:").filter(|_| self.kind == DECL)
    }

    /// Both policy rows depend on the explicit configuration for this file.
    pub fn isolation_file(&self) -> Option<&str> {
        self.candidate().or_else(|| self.name.strip_prefix("isolation:").filter(|_| self.kind == DECL))
    }

    pub fn new(kind: &str, name: impl Into<String>, hash: impl Into<String>) -> Row {
        Row { kind: kind.to_string(), name: name.into(), hash: hash.into() }
    }
}

/// Path states for missing entries and directories.
pub const ABSENT: &str = "-";
pub const DIRECTORY: &str = "d";

/// The git blob id of `bytes`: the SHA-1 of `blob <length>\0` and the bytes, in hex, as `git hash-object` gives.
pub fn blob_id(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", bytes.len()).as_bytes());
    hasher.update(bytes);
    hasher.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 key used by the macOS tracer before signing a copy.
pub fn program_hash(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

/// Files read by a command and any untracked paths that prevent recording.
pub struct ReadRows {
    pub rows: Vec<Row>,
    pub untracked: Vec<String>,
    /// Worktree names owned by this process tree, even if already removed.
    pub outputs: BTreeSet<String>,
}

/// Explain an edit detected during execution or final review.
pub fn changed_while(file: &str, id: &str) -> String {
    format!("{file} changed while {id} ran. Prove again when nothing is editing the tree.")
}

/// Supplies worktree and machine inputs for discovery and execution.
pub trait RowSource {
    /// Returns the absolute worktree root.
    fn top(&self) -> &Path;
    /// Identifies paths in Jin's own state.
    fn private(&self, path: &Path) -> bool;
    /// A created directory owns its contents too. A tracked replacement is still an input.
    /// Never infer ownership through an unresolved parent traversal.
    fn is_output(&self, path: &Path, created: &BTreeSet<PathBuf>, tracked: &BTreeSet<String>) -> bool {
        if created.is_empty() || !path.ancestors().any(|p| created.contains(p)) {
            return false;
        }
        if !created.contains(path) && path.components().any(|c| c == std::path::Component::ParentDir) {
            return false;
        }
        !path.strip_prefix(self.top()).is_ok_and(|p| tracked.contains(&p.to_string_lossy().replace('\\', "/")))
    }
    fn absent_untracked(&self, tracked: &BTreeSet<String>, path: &Path) -> bool {
        let name = match path.strip_prefix(self.top()) {
            Ok(relative) => {
                let name = relative.to_string_lossy().replace('\\', "/");
                if tracked.contains(&name) {
                    return false;
                }
                name
            }
            Err(_) => path.to_string_lossy().into_owned(),
        };
        self.now(STAT, &name).hash == ABSENT
    }
    /// Whether `jin.toml`'s `outside` declares `path`, or a folder holding it, inside the worktree or outside it.
    fn declared_outside(&self, path: &Path) -> bool;
    /// Drops cached hashes before a fresh observation.
    fn forget(&self);
    /// Reads the state of one named input.
    fn now(&self, kind: &str, name: &str) -> Row;
    /// The hash `row` is judged by: its stored hash for a row that never makes a result stale (a settled row, or an
    /// undeclared file outside the worktree), otherwise its hash now. A declared file is always read again.
    fn current(&self, row: &Row) -> String;
    /// Lists the directories that determine which tests exist.
    fn list_rows(&self, root: &str) -> Vec<Row>;
    /// Classifies traced paths and checks that git tracks the worktree inputs.
    fn rows_from_reads(
        &self, reads: &BTreeSet<PathBuf>, kinds: &BTreeMap<PathBuf, &'static str>,
        tracked: &BTreeSet<String>, created: &BTreeSet<PathBuf>,
    ) -> ReadRows;
    /// Finds a worktree input edited during a build or test.
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String>;
}

/// Hash the sorted, distinct rows so identical inputs share a key.
pub fn registration_key(rows: &[Row]) -> String {
    let mut sorted: Vec<&Row> = rows.iter().collect();
    sorted.sort();
    sorted.dedup();
    let mut hasher = sha2::Sha256::new();
    for row in sorted {
        for field in [&row.kind, &row.name, &row.hash] {
            hasher.update(field.as_bytes());
            hasher.update([0u8]);
        }
        hasher.update(b"\n");
    }
    hasher.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// How the name of a group of what a test is built from starts (ruling 69).
pub const BUILT: &str = "build:";

/// The name of the group of what a test is built from (ruling 69): `build:<what>`. What a test is built from is kept
/// apart from what it was seen to read, in the store and in every rule: only the group's name tells them apart.
pub fn build_group(what: &str) -> String {
    format!("{BUILT}{what}")
}

/// Whether `row` is a group of what a test is built from: named by `build_group`, or stored before that name by the
/// cargo or swift runner (`cargo:<package>`, `swift:<targets>`). A group of what a test was seen to read at its start
/// (`<runner>:startup`) is not.
pub fn is_build_group(row: &Row) -> bool {
    row.kind == GROUP && (row.name.starts_with(BUILT)
        || (row.name.starts_with("cargo:") || row.name.starts_with("swift:")) && !row.name.ends_with(":startup"))
}

/// Represent shared inputs by their group name and the digest of their rows.
pub fn group_row(name: &str, members: &[Row]) -> Row {
    Row::new(GROUP, name, registration_key(members))
}
