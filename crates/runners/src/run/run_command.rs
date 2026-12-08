//! `run_command`: the command a check's run starts.

use std::path::{Path, PathBuf};

use checks::Check;
use procio::Cmd;

use super::narrowed_words::narrowed_words;
use super::reader::Reader;
use super::reader_for::reader_for;

/// The command for `check` (spec s11): its `run` words, run from the folder of the check file under `repo_root`, with
/// the check's `env` set on top of the inherited environment, empty stdin and no timeout (the run's limit is the
/// check's `limit_secs`). For a check whose runner builds a named command (cargo, pytest, go, vitest, swift: the
/// runner's `named_command`), `names` narrows the run to those tests; other checks ignore `names`, and a run that
/// does not start its tool (`make pytest`) is run whole, not narrowed, and gets no reporting flag. Whether `names`
/// narrowed the run is `narrows` (`crate::narrows`), which shares this decision; when it cannot, the check runs whole.
/// After the narrowing, a run that starts the tool itself is given its runner's reporting flag
/// (`Reader::report_command`: pytest `v`s to `-v`'s level; go `-v`; vitest `--reporter=verbose`) unless
/// its words already choose one, so a check written plainly names each test it ran (spec s10: one entry per test).
/// The runner decides what starts the tool: pytest when the program is pytest or the word a Python launcher starts
/// is pytest; go when the program's base name is `go` or the word `env` starts is go; vitest when the program is
/// vitest or the word a JavaScript launcher starts is vitest (`tool_at`). Any other run (`make test`,
/// `env make go test`) is left as written. The program is passed as written: a relative program holding a path
/// separator is found by procio under the run's folder (the `cwd`), and a bare name is looked up on PATH. An empty
/// `run` gives an empty program, which is never found.
pub(crate) fn run_command(check: &Check, repo_root: &Path, names: &[String]) -> Cmd {
    let narrowed = narrowed_words(check, names).unwrap_or_else(|| check.run.clone());
    let words = match reader_for(check).ok().and_then(Reader::report_command) {
        Some(report) => report(&narrowed),
        None => narrowed,
    };
    Cmd {
        args: words.iter().skip(1).map(Into::into).collect(),
        cwd: Some(check_folder(check, repo_root)),
        env: check.env.iter().map(|(name, value)| (name.into(), value.into())).collect(),
        ..Cmd::new(words.first().map(String::as_str).unwrap_or(""))
    }
}

/// The folder of the check's file under `repo_root`; `repo_root` itself for a file at the repository's top.
fn check_folder(check: &Check, repo_root: &Path) -> PathBuf {
    match Path::new(&check.file).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => repo_root.join(parent),
        _ => repo_root.to_path_buf(),
    }
}
