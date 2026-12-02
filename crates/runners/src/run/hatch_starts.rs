//! Where `hatch` starts a program, read from hatch 1.18.2 on this machine (`hatch --version`: "Hatch, version
//! 1.18.2").
//!
//! `hatch --help`: "Usage: hatch [OPTIONS] [COMMAND] [ARGS]...", with `-e, --env TEXT`, `-p, --project TEXT`,
//! `-v, --verbose`, `-q, --quiet`, `--color / --no-color`, `--interactive / --no-interactive`, `--data-dir TEXT`,
//! `--cache-dir TEXT` and `--config TEXT`; `--version` and `-h, --help` start nothing and give None.
//!
//! `hatch run --help`: "Usage: hatch run [OPTIONS] [ENV:]ARGS...", "If the first argument contains a colon, then the
//! preceding component will be interpreted as the name of the environment to target", and "you may also provide
//! leading arguments starting with a `+` or `-` to select or exclude certain variables" (`hatch run +py=3.10
//! -version=9000 test:pytest`). hatch's `cli/run/__init__.py` declares `run` with `help_option_names: []` and
//! `ignore_unknown_options`, so every word after `run` is an argument: a first argument of `-h` or `--help` prints
//! the help (None); leading words starting with `+` or `-` are matrix selections, one word each, skipped; the next
//! word is the command, given the rest as written. A command word with a colon gives None: `env:command`
//! (`rpartition(":")`) names the environment and the command in one word, which is not the word of the tool the
//! check runs, so `tool_at` could not compare the two.
//!
//! Script rule: `hatch run` hands the command to `env run`, whose `expand_command` asks "if possible_script in
//! self.scripts" first (the environment's `scripts` table, `[tool.hatch.envs.<env>.scripts]`). A script of exactly
//! that name runs instead and is given the added words; only otherwise is the word started as a program. `hatch run`
//! is hatch's way to start a program in a project environment, so the word is read as what starts.
//!
//! Environment creation is checked from the help and the source, not run: `hatch run` prepares (creates if missing)
//! the environment it targets before it starts anything (`Application.runner_context` calls `prepare_environment`).
//! tests/launchers/hatch.rs runs `hatch run pytest` in a project whose default environment sets
//! `system-packages = true` and `skip-install = true`.

use super::command_word::command_word;

const GLOBAL_FLAGS: &[&str] =
    &["-v", "--verbose", "-q", "--quiet", "--color", "--no-color", "--interactive", "--no-interactive"];
const GLOBAL_VALUED: &[&str] = &["-e", "--env", "-p", "--project", "--data-dir", "--cache-dir", "--config"];

/// The index of the command word in `hatch [OPTIONS] run [+x|-x ...] <command> [args...]` for the `hatch` at
/// `run[at]`, or None for another subcommand, an option the help does not list, a help request, an `env:command`
/// word, or no command word.
pub(crate) fn hatch_starts(run: &[String], at: usize) -> Option<usize> {
    let subcommand = command_word(run, at + 1, GLOBAL_FLAGS, GLOBAL_VALUED)?;
    if run[subcommand] != "run" || matches!(run.get(subcommand + 1)?.as_str(), "-h" | "--help") {
        return None;
    }
    let command = (subcommand + 1..run.len()).find(|&index| !run[index].starts_with(['+', '-']))?;
    (!run[command].contains(':')).then_some(command)
}
