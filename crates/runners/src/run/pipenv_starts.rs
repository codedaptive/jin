//! Where `pipenv` starts a program, read from pipenv 2026.11.0 on this machine (`pipenv --version`: "pipenv, version
//! 2026.11.0").
//!
//! `pipenv --help`: "usage: pipenv [-h] [--version] [--where] [--venv] [--py] [--envs] [--rm] [--bare] [--man]
//! [--support] [--pypi-mirror PYPI_MIRROR] [--verbose] [--quiet] [--clear] [--python PYTHON] [--site-packages |
//! --no-site-packages] COMMAND ...", with `--verbose, -v` and `--quiet, -q`. The options that report and exit (`-h`,
//! `--version`, `--where`, `--venv`, `--py`, `--envs`, `--support`, `--man`), `--rm` and `--bare` are not read, so
//! they give None. `pipenv run --help`: "usage: pipenv run [-h] [--system]", "command  Command to run.".
//!
//! The run parser (cli/options.py, read by `cmd_run` in cli/command.py) keeps only `-h/--help` and `--system`, then
//! takes the command word (`run_command`, `nargs="?"`) and every word after it as written (`run_args`,
//! `nargs=argparse.REMAINDER`: "every argument after the command name ... is captured verbatim and passed through
//! unchanged"). Its own comment says pipenv's options belong before `run` ("Use ``pipenv --verbose run …``"), so an
//! option after `run` other than `--system` (the row's `flags_after`) gives None. `do_run` (routines/shell.py)
//! strips inline `NAME=value` words that prefix the command ("e.g. `pipenv run FOO=bar cmd`") and passes them as
//! environment, so a command word with a `=` gives None too.
//!
//! Script rule: `do_run` builds the command with `project.pipfile.build_script(command, args)`, which takes the
//! Pipfile's `[scripts]` entry of that name first ("Args are appended to the command in [scripts] section of project
//! if found") and only otherwise the word itself. `run` is pipenv's only way to start a program, so it is read as
//! starting the named word: a project script named exactly that word runs instead, and is given the added words.
//!
//! Environment creation is checked from the help and the source, not run: `do_run` calls `ensure_project`, which
//! creates the virtualenv unless `--system` is given. tests/launchers/pipenv.rs runs `pipenv run --system pytest` in a
//! folder with a Pipfile, so it creates none.

use super::command_word::command_word;
use super::launcher_row::launcher_row;

/// The index of the command word in `pipenv [OPTIONS] run [--system] <command> [args...]` for `run[at]` whose base
/// name is `pipenv`, or None when the form cannot be read for certain: any subcommand but `run`, an option the help
/// does not list, no command word, or a command word that starts with `-` or holds a `=`.
pub(crate) fn pipenv_starts(run: &[String], at: usize) -> Option<usize> {
    let row = launcher_row("pipenv")?;
    let next = command_word(run, at + 1, row.flags_before, row.valued_before)?;
    if run[next] != "run" {
        return None;
    }
    let skipped = run.get(next + 1).is_some_and(|word| row.flags_after.contains(&word.as_str()));
    let command = next + 1 + usize::from(skipped);
    run.get(command).filter(|word| !word.starts_with('-') && !word.contains('=')).map(|_| command)
}
