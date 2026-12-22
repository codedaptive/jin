mod blobs;
mod file_states;
mod file_states_error;
#[cfg(test)]
mod file_states_error_tests;
mod git_failure;
#[cfg(test)]
mod git_failure_tests;
mod git_lines;
mod git_records;
mod left_out;
mod roots_error;
#[cfg(test)]
mod roots_error_tests;
mod vcs_read;
#[cfg(test)]
mod vcs_read_tests;
mod worktree_top;
pub use git_lines::git_lines;
pub use git_records::git_records;
pub use worktree_top::worktree_top;
use vcs_read::vcs_read;
use ccvcslib::Vcs;
use cjin_repo::{FileStates, Files, Repo, Repository};
use cjin_repo::LiveSet;
mod head;
mod head_line;
mod is_ancestor;
mod live_folders;
mod live_set;
use cjin_tree::CommitTree;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Git;
impl Repository for Git {
    fn head(&self, top: &Path) -> Result<Option<String>, String> {
        head::head(top)
    }
    fn is_ancestor(&self, top: &Path, commit: &str) -> Result<bool, String> {
        is_ancestor::is_ancestor(top, commit)
    }
    fn live_set(&self, top: &Path) -> Result<Option<LiveSet>, String> {
        live_set::live_set(top)
    }
    fn files(&self, top: &Path) -> Result<Files, String> {
        let entries = vcs_read("git ls-files", |vcs| vcs.tracked_entries(top), |e| format!("tracked files: {e}"))?;
        let tracked: std::collections::BTreeSet<String> =
            entries.into_iter().map(|e| e.path.to_string_lossy().replace('\\', "/")).collect();
        let untracked = vcs_read("git ls-files --others", |vcs| vcs.untracked_entries(top), |e| format!("untracked files: {e}"))?;
        let untracked: Vec<String> = untracked.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
        let visible: std::collections::BTreeSet<String> =
            tracked.iter().cloned().chain(untracked.into_iter().filter(|p| !p.ends_with('/'))).collect();
        let ignored = git_records(top, &["ls-files", "-z", "-o", "-i", "--exclude-standard"])
            .map_err(|e| format!("ignored files: {e}"))?
            .into_iter()
            .filter(|p| !p.ends_with('/'))
            .collect();
        Ok(Files { tracked, visible, ignored })
    }
    fn left_out_files(&self, top: &Path) -> Result<BTreeSet<String>, String> {
        left_out::left_out_files(top)
    }
    fn file_states(&self, top: &Path) -> Result<FileStates, String> {
        file_states::file_states(top)
    }
    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, String> {
        file_states::file_states_at(top, rev)
    }
    fn blobs(&self, top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, String> {
        blobs::blobs(top, ids)
    }
}
pub fn open_repo(dir: &Path) -> Result<Repo, String> {
    let top = worktree_top(dir)?;
    let shallow = git_lines(&top, &["rev-parse", "--is-shallow-repository"])?;
    if shallow.first().map(String::as_str) == Some("true") {
        return Err("4:This is a shallow clone: it hides the repository's first commit, which is the repository's id.\n\
            tool fault: shallow-clone; slower path: git fetch --unshallow, then the same command"
            .to_string());
    }
    let roots = git_lines(&top, &["rev-list", "--max-parents=0", "HEAD"]).map_err(roots_error::roots_error)?;
    let id = roots.into_iter().min().ok_or("The repository has no commit. Commit once before proving.")?;
    Ok(Repo { top, id })
}

/// The tree of `commit` in the repository at `top` (`git ls-tree -r -t -z`).
pub fn read_tree(top: &Path, commit: &str) -> Result<CommitTree, String> {
    let mut tree = CommitTree { states: BTreeMap::new(), members: BTreeMap::new() };
    tree.members.insert(String::new(), BTreeSet::new());
    for line in git_records(top, &["ls-tree", "-r", "-t", "-z", "--full-tree", commit])? {
        let Some((meta, path)) = line.split_once('\t') else { continue };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, kind, oid] = fields[..] else { continue };
        let state = match kind {
            "tree" => "d".to_string(),
            _ if mode == "100755" => format!("{oid}+x"),
            _ => oid.to_string(),
        };
        tree.states.insert(path.to_string(), state);
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        tree.members.entry(parent.to_string()).or_default().insert(name.to_string());
    }
    Ok(tree)
}
