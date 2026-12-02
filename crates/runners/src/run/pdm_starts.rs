//! Where `pdm` starts a program, read from pdm 2.29.7 on this machine (`pdm --version`: "PDM, version 2.29.7").
//!
//! `pdm --help`: "Usage: pdm [-h] [-V] [-c CONFIG] [-v | -q] [--no-cache] [-I] [--pep582 [SHELL]] [-n]", with
//! `-c, --config CONFIG`, `-v, --verbose`, `-q, --quiet`, `--no-cache`, `-I, --ignore-python` and
//! `-n, --non-interactive`. `--pep582 [SHELL]` takes an optional value, so the word after it cannot be read for
//! certain; it gives None, as do `-h` and `-V`.
//!
//! `pdm run --help`: "Usage: pdm run [-h] [-v | -q] [-g] [-p PROJECT_PATH] [-k SKIP] [--venv [NAME]] [-l | -j] [-s]
//! [--recreate] [--env KEY=VALUE] [--env-file FILE] [--working-dir DIR] [script] ...". pdm's
//! `cli/commands/run.py` (`Command.add_arguments`) declares `script` with `nargs="?"` and `args` with
//! `nargs=argparse.REMAINDER`, so every word after the script goes to it as written. `--venv [NAME]` takes an optional
//! value and gives None; `-l`/`--list` and `-j`/`--json` print the script table and start nothing; `--` and any other
//! option give None. With no script, `Command.handle` warns "No command is given, default to the Python REPL." and
//! starts `python`, a word the run does not contain, so that gives None too.
//!
//! Script rule: `TaskRunner.run` asks `get_task` first, which looks the word up in the project's
//! `[tool.pdm.scripts]` ("if script_name not in self.project.scripts: return None"). A script of exactly that name
//! runs instead and is given the added words; only otherwise is the word started as a program. `pdm run` is pdm's
//! only way to start a program in the project's environment, so the word is read as what starts.
//!
//! Environment creation is checked from the help and the source, not run: `pdm run` can create an environment before it
//! starts anything ("python.use_venv is on, creating a virtualenv for this project...", `project/core.py`).
//! tests/launchers/pdm.rs runs `pdm run pytest` with `PDM_USE_VENV=false`, where pdm reports that `__pypackages__` is
//! detected and uses its PEP 582 mode.

use super::command_word::command_word;
use super::launcher_row::launcher_row;

/// The index of the script word in `pdm [OPTIONS] run [OPTIONS] <script> [args...]` for the `pdm` at `run[at]`, or
/// None for another subcommand, an option the help does not list or whose value is optional, or no script word.
pub(crate) fn pdm_starts(run: &[String], at: usize) -> Option<usize> {
    let row = launcher_row("pdm")?;
    let subcommand = command_word(run, at + 1, row.flags_before, row.valued_before)?;
    if run[subcommand] != "run" {
        return None;
    }
    command_word(run, subcommand + 1, row.flags_after, row.valued_after)
}
