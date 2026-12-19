//! Git worktrees and commit trees.
mod blobs;
mod file_states;
mod left_out;
use ccvcslib::{GitVcs, Vcs};
use cjin_repo::{FileStates, Files, Repo, Repository};
use cjin_tree::CommitTree;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub struct Git;
impl Repository for Git {
    fn files(&self, top: &Path) -> Result<Files, String> {
        let entries = GitVcs::default().tracked_entries(top).map_err(|e| format!("tracked files: {e}"))?;
        let tracked: std::collections::BTreeSet<String> =
            entries.into_iter().map(|e| e.path.to_string_lossy().replace('\\', "/")).collect();
        let untracked = GitVcs::default().untracked_entries(top).map_err(|e| format!("untracked files: {e}"))?;
        let untracked: Vec<String> = untracked.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
        let visible: std::collections::BTreeSet<String> =
            tracked.iter().cloned().chain(untracked.into_iter().filter(|p| !p.ends_with('/'))).collect();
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
    fn blobs(&self, top: &Path, ids: &[String]) -> BTreeMap<String, Vec<u8>> {
        blobs::blobs(top, ids)
    }
}
pub fn open_repo(dir: &Path) -> Result<Repo, String> {
    let top =
        GitVcs::default().working_copy_root(dir).map_err(|e| format!("{} is not in a git worktree ({e}).", dir.display()))?;
    let shallow = git_lines(&top, &["rev-parse", "--is-shallow-repository"])?;
    if shallow.first().map(String::as_str) == Some("true") {
        return Err("4:This is a shallow clone: it hides the repository's first commit, which is the repository's id.\n\
            tool fault: shallow-clone; slower path: git fetch --unshallow, then the same command"
            .to_string());
    }
    let roots =
        git_lines(&top, &["rev-list", "--max-parents=0", "HEAD"]).map_err(|e| format!("{e}. Commit once before proving."))?;
    let id = roots.into_iter().min().ok_or("The repository has no commit. Commit once before proving.")?;
    Ok(Repo { top, id })
}

/// The lines git prints for `args` in `dir`, or Err with git's message. Only for questions ccvcslib has no call
/// for; everything else goes through ccvcslib.
pub fn git_lines(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output =
        Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect())
}
/// The NUL-ended records git prints for `args` (which must ask for `-z`) in `dir`, or Err with git's message: paths
/// come as git stores them, never quoted.
pub fn git_records(dir: &Path, args: &[&str]) -> Result<Vec<String>, String> {
    let output =
        Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&output.stderr).trim()));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| format!("git {}: a path is not UTF-8 ({e})", args.join(" ")))?;
    Ok(text.split('\0').filter(|record| !record.is_empty()).map(str::to_string).collect())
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
