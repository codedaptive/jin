mod git_listing;
pub use git_listing::GitListing;
mod git_view;
pub use git_view::GitView;
#[cfg(test)]
mod git_view_tests;
mod watch_mode;
pub use watch_mode::WatchMode;
#[cfg(test)]
mod watch_mode_tests;
mod watcher;
pub use watcher::Watcher;
mod watch_clock;
pub use watch_clock::WatchClock;
mod watch_event_source;
pub use watch_event_source::WatchEventSource;
mod watch_event;
pub use watch_event::WatchEvent;
mod watch_signal;
pub use watch_signal::WatchSignal;
mod watch_report;
pub use watch_report::WatchReport;
mod watch_judgment;
pub use watch_judgment::WatchJudgment;
mod watch_judge;
pub use watch_judge::WatchJudge;
#[cfg(test)]
mod watch_judge_tests;
mod watch_roots;
pub use watch_roots::WatchRoots;
#[cfg(test)]
#[path = "watch_roots_tests.rs"]
mod watch_roots_tests;
mod watch_touches;
pub use watch_touches::watch_touches;
#[cfg(test)]
#[path = "watch_touches_tests.rs"]
mod watch_touches_tests;
mod run_watch_reports;
pub use run_watch_reports::RunWatchReports;
#[cfg(test)]
mod run_watch_reports_tests;
mod cannot_watch;
pub use cannot_watch::CannotWatch;
mod is_build_output;
pub use is_build_output::is_build_output;
mod exe_digest;
pub use exe_digest::exe_digest;
mod build_id;
mod header_declaration;
pub use header_declaration::header_declaration;
#[cfg(test)]
mod header_declaration_tests;
mod without_declaration;
pub use without_declaration::without_declaration;
#[cfg(test)]
mod without_declaration_tests;
mod declaration_free_hash;
pub use declaration_free_hash::declaration_free_hash;
#[cfg(test)]
mod declaration_free_hash_tests;
mod jin_build;
pub use jin_build::jin_build;
mod same_build;
pub use same_build::same_build;
mod written_name;
pub use written_name::written_name;
mod read_name;
pub use read_name::read_name;
mod left_out_read;
pub use left_out_read::left_out_read;
mod cut_side;
pub use cut_side::CUT_SIDE;
mod marker_ends;
mod cut_marker;
pub use cut_marker::cut_marker;
mod cut_count;
pub use cut_count::cut_count;
mod skip_forms;
mod earlier_skip;
pub use earlier_skip::earlier_skip;
mod skip;
pub use skip::skip;
mod never_equal;
pub use never_equal::never_equal;
mod unreadable_name;
pub use unreadable_name::unreadable_name;
mod changed_files;
pub use changed_files::changed_files;
mod tests_left;
pub use tests_left::tests_left;
#[cfg(test)]
mod tests_left_tests;
mod ran;
pub use ran::Ran;
mod changed_while;
pub use changed_while::changed_while;
#[cfg(test)]
mod changed_while_tests;
mod mark_deadline;
pub use mark_deadline::MARK_DEADLINE;
mod late_reports;
pub use late_reports::late_reports;
#[cfg(test)]
mod late_reports_tests;
mod watched_changes;
pub use watched_changes::WatchedChanges;
#[cfg(test)]
mod watched_changes_tests;
mod change_margin;
pub use change_margin::change_margin;
mod whole_second;
pub use whole_second::whole_second;
mod recorded;
pub use recorded::Recorded;
mod before_run;
pub use before_run::BeforeRun;
mod is_output_under;
pub use is_output_under::is_output_under;
mod reason;
pub use reason::Reason;
#[cfg(test)]
mod reason_tests;
mod reason_parse;
#[cfg(test)]
mod reason_parse_tests;
mod run_evidence;
pub use run_evidence::RunEvidence;
mod row_source;
pub use row_source::RowSource;
pub mod session;
mod settled;
pub use settled::{settled, COMPILER_ENV};
mod pinned;
pub use pinned::pinned;
use sha1::{Digest, Sha1};
use std::collections::BTreeSet;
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
pub const ENV: &str = "env";
pub const UNSET: &str = "unset";
mod env_digest;
pub use env_digest::env_digest;
#[cfg(test)]
#[path = "env_digest_tests.rs"]
mod env_digest_tests;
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

pub const ABSENT: &str = "-";
pub const UNCHECKED: &str = "unchecked";
pub const UNREADABLE: &str = "unreadable:";
pub const UNREADABLE_NAMES: &str = "unreadable:names:";
pub const NO_READS: &str = "unreadable:none";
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

mod old_startup_runner;
pub use old_startup_runner::old_startup_runner;

pub fn is_build_group(row: &Row) -> bool {
    row.kind == GROUP && (row.name.starts_with(BUILT)
        || (row.name.starts_with("cargo:") || row.name.starts_with("swift:")) && !row.name.ends_with(":startup"))
}

/// Represent shared inputs by their group name and the digest of their rows.
pub fn group_row(name: &str, members: &[Row]) -> Row {
    Row::new(GROUP, name, registration_key(members))
}
