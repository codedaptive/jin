//! Where `poetry` starts a program, read from poetry 2.5.1 on this machine (`poetry --version`: "Poetry (version
//! 2.5.1)").
//!
//! `poetry help run`: "Usage: run [options] [--] <args>...", "args  The command and arguments/options to run.", with
//! the options every poetry command takes: `-q, --quiet`, `--ansi`, `--no-ansi`, `-n, --no-interaction`,
//! `--no-plugins`, `--no-cache`, `-P, --project=PROJECT`, `-C, --directory=DIRECTORY` and `-v|vv|vvv, --verbose`;
//! `-h, --help` and `-V, --version` print instead of running, so they give None.
//!
//! `Application._configure_run_command` (console/application.py) reorders the words before poetry's option parser
//! reads them. With no `--` among them it moves the options written between `run` and the command before `run` and
//! puts `--` before the command, so in `poetry run -q pytest` the `-q` is poetry's. With a `--` among them it leaves
//! the words as written ("the user has done the right thing and used \"poetry run -- echo hello\""), and the parser
//! reads every option before that `--` as poetry's, those after the command too: in `poetry run pytest -v -- x` the
//! `-v` is poetry's verbosity. So a run with a `--` is read only when the `--` stands right before the command (the
//! row's `dash_dash`).
//!
//! Script rule: `RunCommand.handle` (console/commands/run.py) looks the command word up in `[tool.poetry.scripts]`
//! first ("if scripts and script in scripts: return self.run_script(scripts[script], args)") and only otherwise runs
//! it in the environment (`self.env.execute(*args)`). `run` is poetry's only way to start a program, so it is read as
//! starting the named word: a project script named exactly that word runs instead, and is given the added words.
//!
//! Environment creation is checked from the help and the source, not run: `poetry run` is an `EnvCommand`, and
//! `Application.configure_env` creates the project's environment (`env_manager.create_venv()`) before any such command
//! runs. tests/launchers/poetry.rs runs `poetry run pytest` with `POETRY_VIRTUALENVS_CREATE=false`, so it creates none.

use super::launcher_row::launcher_row;
use super::option_words::option_words;

/// The index of the command word in `poetry [OPTIONS] run [OPTIONS] [--] <command> [args...]` for `run[at]` whose
/// base name is `poetry`, or None when the form cannot be read for certain: any subcommand but `run`, an option the
/// help does not list, no command word, a `--` after the command word when none stands right before it, or a `--`
/// right before it when the row's `dash_dash` is false.
pub(crate) fn poetry_starts(run: &[String], at: usize) -> Option<usize> {
    let row = launcher_row("poetry")?;
    let subcommand = first_word(run, at + 1, row.flags_before, row.valued_before)?;
    if run[subcommand] != "run" {
        return None;
    }
    let command = first_word(run, subcommand + 1, row.flags_after, row.valued_after)?;
    if run[command] == "--" {
        return run.get(command + 1).filter(|_| row.dash_dash).map(|_| command + 1);
    }
    (!run[command + 1..].iter().any(|word| word == "--")).then_some(command)
}

/// The index of the first word from `run[from]` that is `--` or not one of the options `flags` and `valued` or their
/// values; None at an unlisted option or the run's end.
fn first_word(run: &[String], from: usize, flags: &[&str], valued: &[&str]) -> Option<usize> {
    let mut next = from;
    loop {
        let word = run.get(next)?;
        if word == "--" || !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, flags, valued)?;
    }
}
