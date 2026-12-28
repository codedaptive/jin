mod blobs;
mod commit_answer;
mod commit_of;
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
mod dirty_files;
mod parse_status;
#[cfg(test)]
mod parse_status_tests;
mod parse_tracked;
#[cfg(test)]
mod parse_tracked_tests;
mod place;
mod read_fault;
#[cfg(test)]
mod read_fault_tests;
mod state_of_mode;
#[cfg(test)]
mod state_of_mode_tests;
mod stop_kind_now;
#[cfg(test)]
mod stop_kind_now_tests;
mod tracked;
mod tracked_files;
mod unborn;
mod unborn_answer;
#[cfg(test)]
mod unborn_answer_tests;
mod untracked_files;
mod worktree_top;
pub use git_lines::git_lines;
pub use git_records::git_records;
pub use worktree_top::worktree_top;
use read_fault::read_fault;
use state_of_mode::state_of_mode;
use tracked_files::tracked_files;
use untracked_files::untracked_files;

const READ_OPTIONS: [&str; 4] = ["-c", "diff.autoRefreshIndex=false", "--no-optional-locks", "--no-replace-objects"];
use cjin_repo::{CommitAnswer, FileStates, Files, Repo, Repository};
use cjin_repo::LiveSet;
mod head;
mod is_ancestor;
mod live_folders;
mod live_set;
use cjin_tree::CommitTree;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub struct Git;
impl Repository for Git {
    fn head(&self, top: &Path) -> Result<Option<String>, RunFault> {
        head::head(top)
    }
    fn commit_of(&self, top: &Path, rev: &str) -> CommitAnswer {
        commit_of::commit_of(top, rev)
    }
    fn is_ancestor(&self, top: &Path, commit: &str) -> Result<bool, RunFault> {
        is_ancestor::is_ancestor(top, commit)
    }
    fn live_set(&self, top: &Path) -> Result<Option<LiveSet>, RunFault> {
        live_set::live_set(top)
    }
    fn files(&self, top: &Path) -> Result<Files, RunFault> {
        let tracked: BTreeSet<_> = tracked_files(top)?.into_iter().map(|file| file.path).collect();
        let mut visible = tracked.clone();
        visible.extend(untracked_files(top)?.into_iter().filter(|path| !path.ends_with('/')));
        let ignored = git_records(top, &["ls-files", "-z", "-o", "-i", "--exclude-standard"])
            .map_err(|e| read_fault("ignored files", e))?
            .into_iter()
            .filter(|p| !p.ends_with('/'))
            .collect();
        Ok(Files { tracked, visible, ignored })
    }
    fn left_out_files(&self, top: &Path) -> Result<BTreeSet<String>, RunFault> {
        left_out::left_out_files(top)
    }
    fn file_states(&self, top: &Path) -> Result<FileStates, RunFault> {
        file_states::file_states(top)
    }
    fn file_states_at(&self, top: &Path, rev: &str) -> Result<FileStates, RunFault> {
        file_states::file_states_at(top, rev)
    }
    fn blobs(&self, top: &Path, ids: &[String]) -> Result<BTreeMap<String, Vec<u8>>, RunFault> {
        blobs::blobs(top, ids)
    }
}
pub fn open_repo(dir: &Path) -> Result<Repo, RunFault> {
    let top = worktree_top(dir)?;
    let shallow = git_lines(&top, &["rev-parse", "--is-shallow-repository"])?;
    if shallow.first().map(String::as_str) == Some("true") {
        return Err(RunFault::Failed("4:This is a shallow clone: it hides the repository's first commit, which is the repository's id.\n\
            tool fault: shallow-clone; slower path: git fetch --unshallow, then the same command"
            .to_string()));
    }
    if unborn::unborn(&top)? {
        return Ok(Repo { top, id: None });
    }
    let roots = git_lines(&top, &["rev-list", "--max-parents=0", "HEAD"]).map_err(roots_error::roots_error)?;
    let Some(id) = roots.into_iter().min() else {
        return Err(roots_error::roots_error(RunFault::Failed(
            "git rev-list --max-parents=0 HEAD named no commit".to_string(),
        )));
    };
    Ok(Repo { top, id: Some(id) })
}

pub fn read_tree(top: &Path, commit: &str) -> Result<CommitTree, RunFault> {
    let mut tree = CommitTree { states: BTreeMap::new(), members: BTreeMap::new() };
    tree.members.insert(".".to_string(), BTreeSet::new());
    for line in git_records(top, &["ls-tree", "-r", "-t", "-z", "--full-tree", commit])? {
        let Some((meta, path)) = line.split_once('\t') else { continue };
        let fields: Vec<&str> = meta.split(' ').collect();
        let [mode, kind, oid] = fields[..] else { continue };
        let state = match kind {
            "tree" => "d".to_string(),
            _ => state_of_mode(mode, oid),
        };
        tree.states.insert(path.to_string(), state);
        let (parent, name) = path.rsplit_once('/').unwrap_or((".", path));
        tree.members.entry(parent.to_string()).or_default().insert(name.to_string());
    }
    Ok(tree)
}
