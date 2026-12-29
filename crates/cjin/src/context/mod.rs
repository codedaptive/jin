mod call_home;
mod caller_home;
#[cfg(test)]
mod caller_home_tests;
mod chosen_name;
#[cfg(test)]
mod chosen_name_tests;
mod config_fault;
#[cfg(test)]
mod config_fault_tests;
mod config_text;
#[cfg(test)]
mod config_text_tests;
mod default_levels;
#[cfg(test)]
mod default_levels_tests;
mod environments;
#[cfg(test)]
mod environments_tests;
mod failed_roots;
mod package_roots;
#[cfg(test)]
pub(crate) mod package_roots_tests;
mod repo_name;
mod rows_once;
#[cfg(test)]
mod rows_once_outside_fault_tests;
mod rows_once_set_up;
mod rows_once_source;
#[cfg(test)]
mod rows_once_source_tests;
#[cfg(test)]
mod rows_once_source_walk_tests;
#[cfg(test)]
mod rows_once_tests;
mod setup_failed;
mod tool_copies;
#[cfg(test)]
mod tool_copies_tests;
mod unknown_level;
#[cfg(test)]
mod unknown_level_tests;
#[cfg(test)]
pub(crate) mod unresolved_tests;

pub(crate) use call_home::call_home;
use caller_home::caller_home;
pub(crate) use config_fault::config_fault;
pub(crate) use config_text::config_text;
pub(crate) use default_levels::default_levels;
pub(crate) use failed_roots::FailedRoots;
pub(crate) use unknown_level::unknown_level;
pub(crate) use package_roots::package_roots;
pub(crate) use repo_name::repo_name;
pub(crate) use rows_once::RowsOnce;
pub(crate) use setup_failed::SetupFailed;
use chosen_name::chosen_name;
use cjin_cases::JinConfig;
use cjin_config::config_from_text;
use cjin_evaluator::Evaluator;
use cjin_repo::Repository;
use cjin_repo_git::{open_repo, Git};
use cjin_runner::RunFault;
use cjin_tree::CommitTree;
use environments::environments;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;
use std::path::PathBuf;

pub(crate) struct Context {
    pub repo: cjin_repo::Repo,
    pub config: JinConfig,
    pub failed: FailedRoots,
    pub tracked: BTreeSet<String>,
    pub left_out: BTreeSet<String>,
    pub evaluator: RowsOnce,
    pub state_folder: PathBuf,
    pub name: Option<String>,
    pub state: Option<PathBuf>,
    pub tools: Option<PathBuf>,
}
pub(crate) fn load_config(top: &Path) -> Result<JinConfig, String> {
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| top.join("jin.toml"), std::path::PathBuf::from);
    let text = config_text(&path)?.ok_or_else(|| {
        format!("{}: it is not there. Run cjin init: it writes jin.toml with the runners it finds at the top of the repository and drafts \
            the zones. Or write it yourself, starting from:\n{}", path.display(), cjin_config::template_for(top))
    })?;
    let mut config = config_from_text(&text, &path).map_err(config_fault)?;
    cjin_runner::set_limits(config.limits.test, config.limits.build);
    default_levels(&mut config, &path);
    Ok(config)
}

pub(crate) fn open_context(write: bool) -> Result<Context, RunFault> {
    open_context_with(write, None)
}

pub(crate) fn open_context_with(write: bool, config: Option<(JinConfig, FailedRoots)>) -> Result<Context, RunFault> {
    open_context_in(write, config, call_home())
}

pub(crate) fn open_context_in(write: bool, config: Option<(JinConfig, FailedRoots)>, home: Option<&OsStr>) -> Result<Context, RunFault> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let (config, failed) = match config {
        Some(given) => given,
        None => package_roots(&Git, &repo.top, load_config(&repo.top)?)?,
    };
    let cjin_repo::Files { tracked, mut visible, .. } = Git.files(&repo.top).map_err(cjin_procedure::git_fault)?;
    let left_out = Git.left_out_files(&repo.top).map_err(cjin_procedure::git_fault)?;
    let state_folder = state_folder(home)?;
    let name = repo.id.as_deref().map(|id| repo_name(&state_folder, id));
    let state = name.as_deref().map(|name| state_folder.join(name));
    let writable = state.as_deref().filter(|_| write);
    if let Some(dir) = writable {
        std::fs::create_dir_all(dir).map_err(|e| format!("4:{}: {e}", dir.display()))?;
    }
    let private = plain_path::canonical(&state_folder, |_| false).unwrap_or_else(|_| state_folder.clone());
    visible.retain(|p| !repo.top.join(p).starts_with(&private));
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter()), &tracked)
        .excluding(private)
        .with_left_out(&left_out);
    let tools = writable.and_then(tool_copies::tool_copies);
    let evaluator = RowsOnce::new(environments(&config, evaluator, home));
    Ok(Context { repo, config, failed, tracked, left_out, evaluator, state_folder, name, state, tools })
}

pub(crate) fn state_folder(home: Option<&OsStr>) -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("CJIN_STATE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.map(|h| PathBuf::from(h).join(".local/state")))
    };
    base.map(|b| b.join("ccjin")).ok_or_else(|| "4:No home folder for the database; set CJIN_STATE_DIR.".into())
}
