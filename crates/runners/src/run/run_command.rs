//! `run_command`: the command a check's run starts.

use std::path::{is_separator, Path, PathBuf};

use checks::Check;
use procio::Cmd;

use super::reader_for::reader_for;

/// The command for `check` (spec s11): its `run` words, run from the folder of the check file under `repo_root`,
/// with the check's `env` set on top of the inherited environment, empty stdin and no timeout (the run's limit is
/// the check's `limit_secs`). For a check whose runner builds a named command (cargo's `failed_command`), `names`
/// narrows the run to those tests; other checks ignore `names`. A relative program holding a path separator is
/// joined to that folder, so it does not depend on Tensile's own folder; a bare name is looked up on PATH. An empty
/// `run` gives an empty program, which is never found.
pub(crate) fn run_command(check: &Check, repo_root: &Path, names: &[String]) -> Cmd {
    let narrowed = reader_for(check)
        .ok()
        .and_then(|reader| reader.runner()?.named_command)
        .and_then(|named| named(&check.run, names));
    let words = narrowed.unwrap_or_else(|| check.run.clone());
    let cwd = check_folder(check, repo_root);
    let program = words.first().map(String::as_str).unwrap_or("");
    let program = if program.chars().any(is_separator) && Path::new(program).is_relative() {
        cwd.join(program).into_os_string()
    } else {
        program.into()
    };
    Cmd {
        args: words.iter().skip(1).map(Into::into).collect(),
        cwd: Some(cwd),
        env: check.env.iter().map(|(name, value)| (name.into(), value.into())).collect(),
        ..Cmd::new(program)
    }
}

/// The folder of the check's file under `repo_root`; `repo_root` itself for a file at the repository's top.
fn check_folder(check: &Check, repo_root: &Path) -> PathBuf {
    match Path::new(&check.file).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => repo_root.join(parent),
        _ => repo_root.to_path_buf(),
    }
}
