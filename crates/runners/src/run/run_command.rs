//! `run_command`: the command a check's run starts.

use std::path::{is_separator, Path, PathBuf};

use checks::Check;
use procio::Cmd;

use super::reader::Reader;
use super::reader_for::reader_for;

/// The command for `check` (spec s11): its `run` words, run from the folder of the check file under `repo_root`, with
/// the check's `env` set on top of the inherited environment, empty stdin and no timeout (the run's limit is the
/// check's `limit_secs`). For a check whose runner builds a named command (cargo, pytest, go, vitest, swift: the
/// runner's `named_command`), `names` narrows the run to those tests; other checks ignore `names`, and a run that
/// does not start its tool (`make pytest`) is run whole, not narrowed, and gets no reporting flag. After the
/// narrowing, a run that starts the tool itself is given its runner's reporting flag (`Reader::report_command`:
/// pytest's `-v`, go's `-v`, vitest's `--reporter=verbose`) unless its words already choose one, so a check written
/// plainly names each test it ran (spec s10 duty 3). The runner decides what starts the tool: pytest when the program
/// is pytest or the word a Python launcher starts is pytest; go when the program's base name is `go` or the word `env`
/// starts is go; vitest when the program is vitest or the word a JavaScript launcher starts is vitest (`tool_at`). Any
/// other run (`make test`, `env make go test`) is left as written. A relative program holding a path separator is
/// joined to that folder, so it does not depend on Tensile's own folder; a bare name is looked up on PATH. An empty
/// `run` gives an empty program, which is never found.
pub(crate) fn run_command(check: &Check, repo_root: &Path, names: &[String]) -> Cmd {
    let reader = reader_for(check).ok();
    let narrowed = reader
        .and_then(|reader| reader.runner()?.named_command)
        .and_then(|named| named(&check.run, names))
        .unwrap_or_else(|| check.run.clone());
    let words = match reader.and_then(Reader::report_command) {
        Some(report) => report(&narrowed),
        None => narrowed,
    };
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
