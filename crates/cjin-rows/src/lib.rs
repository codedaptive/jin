//! One registration row.

/// A worktree path (relative, `/`-separated); its hash is its `path_state`.
pub const WT: &str = "wt";
/// A worktree path only looked at (stat, access): its hash is whether it exists and as what (`f`, `d` or `-`).
pub const STAT: &str = "stat";
/// A path outside the worktree (absolute): the toolchain, the environment, a declared `outside` input; hashed by
/// size and modification time.
pub const OUT: &str = "out";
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
