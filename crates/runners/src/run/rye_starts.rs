//! Where `rye` starts a program, read from rye 0.44.0 on this machine (`rye --version`: "rye 0.44.0", "commit: unknown
//! (e21393834 2025-02-26)"), and from the source of that build (rye/src/cli/run.rs at commit e213938).
//!
//! `rye --help`: "Usage: rye [OPTIONS] [COMMAND]", with `--env-file <ENV_FILE>  Load one or more .env files` (one file
//! per `--env-file`: a `Vec<PathBuf>` with `#[arg(long)]` in src/cli/mod.rs), `--version` and `-h, --help`, which
//! print instead of running and give None. `rye run --help`: "Usage: rye run [OPTIONS] [COMMAND]", with
//! `-l, --list  List all commands`, `--pyproject <PYPROJECT_TOML>  Use this pyproject.toml file` and `-h, --help`;
//! `-l` lists the scripts instead of running one, so it gives None, as does `--`.
//!
//! In run.rs the command is a clap `external_subcommand` (`External(Vec<OsString>)`): every word from the command on
//! is kept as written, and the words after the command word are appended to what runs (`args.into_iter().skip(1)`).
//!
//! Script rule: `invoke_script` looks the command word up with `pyproject.get_script_cmd(&args[0]...)`, which takes an
//! executable of that name in the virtualenv's bin folder first (`Script::External`) and only otherwise reads
//! `[tool.rye.scripts]`. `run` is rye's only way to start a program, so it is read as starting the named word: where
//! the virtualenv's bin folder holds no executable of that name, a project script named exactly that word runs
//! instead, and is given the added words.
//!
//! Checked from the help and the source, not run: `execute` syncs the virtualenv before anything else ("make sure we
//! have the minimal virtualenv": `sync(SyncOptions::python_only()...)`).

use super::command_word::command_word;
use super::launcher_row::launcher_row;

/// The index of the command word in `rye [--env-file <file>] run [--pyproject <file>] <command> [args...]` for
/// `run[at]` whose base name is `rye`, or None when the form cannot be read for certain: any subcommand but `run`, an
/// option the help does not list (`-l` and `--` included), or no command word.
pub(crate) fn rye_starts(run: &[String], at: usize) -> Option<usize> {
    let row = launcher_row("rye")?;
    let subcommand = command_word(run, at + 1, row.flags_before, row.valued_before)?;
    if run[subcommand] != "run" {
        return None;
    }
    command_word(run, subcommand + 1, row.flags_after, row.valued_after)
}
