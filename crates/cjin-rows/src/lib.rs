//! Registration rows and the interface for reading their current state.
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// A worktree path (relative, `/`-separated); its hash is its `path_state`.
pub const WT: &str = "wt";
/// A worktree path only looked at (stat, access): its hash is whether it exists and as what (`f`, `d` or `-`).
pub const STAT: &str = "stat";
/// A path outside the worktree (absolute): the toolchain, the environment, a declared `outside` input; hashed by
/// size and modification time.
pub const OUT: &str = "out";
/// The original executable behind a traced copy, by absolute path and file contents.
pub const PROGRAM: &str = "program";
/// A worktree folder's member names; its hash is `list_state`.
pub const LIST: &str = "list";
/// An environment variable from `caller_env`; its hash is the value.
pub const ENV: &str = "env";
/// A group of rows stored once (`group_row`); its hash is the digest of its members' hashes.
pub const GROUP: &str = "group";
/// A declaration: a tool's version (`version:<command>`) or the platform.
pub const DECL: &str = "decl";

/// A row: its kind, its path or name, and the hash it had when the test ran.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Row {
    pub kind: String,
    pub name: String,
    pub hash: String,
}

impl Row {
    /// Keeps the kind, name and recorded hash together.
    pub fn new(kind: &str, name: impl Into<String>, hash: impl Into<String>) -> Row {
        Row { kind: kind.to_string(), name: name.into(), hash: hash.into() }
    }
}

/// The state of a path that does not exist.
pub const ABSENT: &str = "-";
/// The state of a directory.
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

/// The same diagnosis applies during execution and the final review of saved inputs.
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
    /// Drops cached hashes before a fresh observation.
    fn forget(&self);
    /// Reads the state of one named input.
    fn now(&self, kind: &str, name: &str) -> Row;
    /// Lists the directories that determine which tests exist.
    fn list_rows(&self, root: &str) -> Vec<Row>;
    /// Classifies traced paths and checks that git tracks the worktree inputs.
    fn rows_from_reads(
        &self,
        reads: &BTreeSet<PathBuf>,
        kinds: &BTreeMap<PathBuf, &'static str>,
        tracked: &BTreeSet<String>,
        created: &BTreeSet<PathBuf>,
    ) -> ReadRows;
    /// Finds a worktree input edited during a build or test.
    fn changed_since(&self, rows: &[Row], started: SystemTime) -> Option<String>;
}

/// The hash of `rows`, sorted and without repeats: two runs that read the same inputs in the same states share
/// a key.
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

/// One row standing for `members` (a package's whole local compilation graph, shared by every test of the package):
/// its name, and as its hash the digest of the members' hashes. A registration holds this one row; the members are
/// stored once per (name, hash).
pub fn group_row(name: &str, members: &[Row]) -> Row {
    Row::new(GROUP, name, registration_key(members))
}
