//! Assemble the worktree or commit snapshot for a verb.
mod tool_copies;
use cjin_cases::JinConfig;
use cjin_config::config_from_text;
use cjin_evaluator::Evaluator;
use cjin_repo::Repository;
use cjin_repo_git::{open_repo, Git};
use cjin_tree::CommitTree;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

/// The program owns the repository and machine state used by a verb.
pub(crate) struct Context {
    pub repo: cjin_repo::Repo,
    pub config: JinConfig,
    pub tracked: BTreeSet<String>,
    pub visible: BTreeSet<String>,
    pub evaluator: Evaluator,
    pub state_folder: PathBuf,
    pub state: PathBuf,
    pub tools: Option<PathBuf>,
}
/// The `jin.toml` at the top of the worktree (or the file `CJIN_CONFIG` names). Err with the cause and the fix: a missing file, a file in Jin 1's
/// form (`[[check]]`), a parse error, or a runner of a kind Jin 2.0 does not know.
pub(crate) fn load_config(top: &Path) -> Result<JinConfig, String> {
    let path = std::env::var_os("CJIN_CONFIG").map_or_else(|| top.join("jin.toml"), std::path::PathBuf::from);
    let text = std::fs::read_to_string(&path).map_err(|e| {
        format!("{}: {e}. Run cjin init: it writes jin.toml with the runners it finds at the top of the repository and drafts \
            the zones. Or write it yourself, starting from:\n{}", path.display(), cjin_config::template_for(top))
    })?;
    let config = config_from_text(&text, &path)?;
    cjin_config::require_levels(&config, &path).map_err(|e| format!("3:{e}"))?;
    Ok(config)
}

/// `config` with each cargo runner's roots as the packages they hold (`cjin_runner_cargo::package_roots`, ruling 67):
/// a folder of packages is a root `init` and every other verb accept alike.
pub(crate) fn package_roots(top: &Path, mut config: JinConfig) -> Result<JinConfig, String> {
    for runner in config.runners.iter_mut().filter(|r| r.kind == "cargo") {
        let roots: Vec<String> = runner.roots.iter().map(|r| r.path.clone()).collect();
        runner.roots = cjin_runner_cargo::package_roots(top, &roots)?.iter().map(|r| cjin_cases::TestRoot::from(r.as_str())).collect();
    }
    Ok(config)
}

/// The evaluator knows which test files run one case per process and which files outside the worktree are declared.
fn environments(config: &JinConfig, evaluator: Evaluator) -> Evaluator {
    evaluator.with_isolation(&config.feedback.per_case).with_outside(&config.outside)
}

/// The context of the worktree holding the current folder. Only errors marked `3:` are refusals. With `write`, the
/// state folder is made when missing and the traceable tool copies are linked into it; without, nothing is created
/// or changed (ruling 38: `prove --plan` and `proven`).
pub(crate) fn open_context(write: bool) -> Result<Context, String> {
    open_context_with(write, None)
}

/// `open_context`, with `config` in place of the `jin.toml` on disk when given (`cjin init`, which writes the file only
/// once it succeeds, ruling 76).
pub(crate) fn open_context_with(write: bool, config: Option<JinConfig>) -> Result<Context, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("4:current folder: {e}"))?;
    let repo = open_repo(&cwd)?;
    let config = match config {
        Some(config) => config,
        None => package_roots(&repo.top, load_config(&repo.top)?)?,
    };
    let cjin_repo::Files { tracked, mut visible } = Git.files(&repo.top).map_err(|e| format!("4:{e}"))?;
    let state_folder = state_folder()?;
    let state = state_folder.join(&repo.id);
    if write {
        std::fs::create_dir_all(&state).map_err(|e| format!("4:{}: {e}", state.display()))?;
    }
    let private = state_folder.canonicalize().unwrap_or_else(|_| state_folder.clone());
    visible.retain(|p| !repo.top.join(p).starts_with(&private));
    let evaluator = Evaluator::with_visible(&repo.top, CommitTree::from_paths(visible.iter()), &tracked).excluding(private);
    let tools = if write { tool_copies::tool_copies(&state) } else { None };
    let evaluator = environments(&config, evaluator);
    Ok(Context { repo, config, tracked, visible, evaluator, state_folder, state, tools })
}

/// All caches and the database share the same state folder for this invocation.
pub(crate) fn state_folder() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("CJIN_STATE_DIR").filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    };
    base.map(|b| b.join("ccjin")).ok_or_else(|| "4:No home folder for the database; set CJIN_STATE_DIR.".into())
}
