mod blobs;
mod dirty_files;
mod failure_reason;
#[cfg(test)]
mod failure_reason_tests;
mod file_states;
mod git_bytes;
mod git_failure;
#[cfg(test)]
mod git_failure_tests;
mod git_lines;
mod git_records;
mod left_out;
mod masked_urls;
#[cfg(test)]
mod masked_urls_tests;
mod parse_status;
#[cfg(test)]
mod parse_status_tests;
mod parse_tracked;
#[cfg(test)]
mod parse_tracked_tests;
mod passes_through;
#[cfg(test)]
mod passes_through_tests;
mod place;
mod roots_error;
#[cfg(test)]
mod roots_error_tests;
mod state_of_mode;
#[cfg(test)]
mod state_of_mode_tests;
mod tracked;
mod tracked_files;
mod untracked_files;
mod worktree_top;
pub use git_lines::git_lines;
pub use git_records::git_records;
pub use worktree_top::worktree_top;
use tracked_files::tracked_files;
use untracked_files::untracked_files;
use cjin_repo::{FileStates, Files, Repo, Repository};
use cjin_tree::CommitTree;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Git;
impl Repository for Git {
    fn files(&self, top: &Path) -> Result<Files, String> {
        let tracked: BTreeSet<_> = tracked_files(top)?.into_iter().map(|entry| entry.path).collect();
        let mut visible = tracked.clone();
        visible.extend(untracked_files(top)?.into_iter().filter(|path| !path.ends_with('/')));
        Ok(Files { tracked, visible })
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
