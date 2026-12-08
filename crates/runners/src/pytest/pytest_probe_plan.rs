//! `pytest_probe_plan`: whether the pytest a run starts is asked its version, pinned by a lock, or unreadable.

use procio::Cmd;

use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;
use crate::runner::ProbePlan;
use checks::program_base_name;

/// uv's settings that move a `uv run` off the root project's locked environment, which uv reads from the
/// environment: `UV_PROJECT`, `UV_WORKING_DIR` and `UV_NO_PROJECT` (`--project`, `--directory` and `--no-project`
/// in `uv run --help`), and `UV_ACTIVE` (`--active`).
const UV_MOVES: &[&str] = &["UV_PROJECT", "UV_WORKING_DIR", "UV_NO_PROJECT", "UV_ACTIVE"];

/// How `tool` is treated for a run of `base`, `read_root_file` giving the text of a file named relative to the
/// repository root. `Ask` for any tool but pytest, for a run whose program is pytest itself (`pytest`,
/// `.venv/bin/pytest`), and for a pytest word the readers (`tool_at`) do not reach from a program that is no launcher
/// or a `python*` one (`make pytest`, `python script.py pytest`, asked as `pytest_version_probe` says). `Unreadable`
/// when they do not reach it from any other launcher (`pdm run --venv test pytest`). For a pytest a launcher starts,
/// from the run's words before the pytest word:
/// - an optional `env` with only `NAME=VALUE` words after it, then nothing or a `python*` program with options that
///   name no launcher (`env CI=1 pytest`, `python3 -m pytest`): `Ask`, since the probe makes no environment;
/// - that optional `env` part, then exactly `<maker> run`, the maker's root lock naming pytest (`poetry.lock`,
///   `uv.lock`, `Pipfile.lock`, `pdm.lock`, rye's `requirements.lock` or `requirements-dev.lock`) and, for uv, no
///   `UV_MOVES` setting in the check's environment or the `env` words: `Pinned`, as that lock is a pinning file in
///   every cover and pins the pytest that runs;
/// - anything else: `Unreadable`. Any other word may take the run out of the root project or its lock (`--no-project`,
///   `-C sub`, `--with pytest==7`, `pipenv run --system`, `poetry run python -m pytest`, `uv tool run`), and a
///   launcher with no shape here (hatch, `pipx run`, `uvx`) or a lock that does not name pytest pins nothing.
pub(crate) fn pytest_probe_plan(tool: &str, base: &Cmd, read_root_file: &dyn Fn(&str) -> Option<String>) -> ProbePlan {
    if tool != "pytest" {
        return ProbePlan::Ask;
    }
    let run: Vec<String> =
        std::iter::once(&base.program).chain(&base.args).map(|w| w.to_string_lossy().into_owned()).collect();
    let Some(at) = tool_at(&run, "pytest", is_python_launcher) else {
        let program = program_base_name(&run[0]);
        let unread = is_python_launcher(program) && !program.starts_with("python");
        return if unread { ProbePlan::Unreadable } else { ProbePlan::Ask };
    };
    let (assignments, rest) = env_prefix(&run[..at]);
    match rest {
        [] => ProbePlan::Ask,
        [python, options @ ..]
            if program_base_name(python).starts_with("python")
                && !options.iter().any(|word| is_python_launcher(program_base_name(word))) =>
        {
            ProbePlan::Ask
        }
        [maker, word] if word == "run" && pins(program_base_name(maker), base, assignments, read_root_file) => {
            ProbePlan::Pinned
        }
        _ => ProbePlan::Unreadable,
    }
}

/// `words` split after a leading `env` and the `NAME=VALUE` words that follow it: those assignments, and the rest.
/// Words with no leading `env` are all rest.
fn env_prefix(words: &[String]) -> (&[String], &[String]) {
    if words.first().is_none_or(|word| program_base_name(word) != "env") {
        return (&[], words);
    }
    let count = words[1..].iter().take_while(|word| assigned_name(word).is_some()).count();
    (&words[1..=count], &words[count + 1..])
}

/// The name a `NAME=VALUE` word sets; None for a word that is not one (an option, a program).
fn assigned_name(word: &str) -> Option<&str> {
    word.split_once('=').map(|(name, _)| name).filter(|name| !name.is_empty() && !name.starts_with('-'))
}

/// Whether `maker run` pins its pytest: the maker's root lock names pytest, and for uv no `UV_MOVES` setting is in
/// the check's environment (`base.env`) or the `env` words' `assignments`.
fn pins(maker: &str, base: &Cmd, assignments: &[String], read_root_file: &dyn Fn(&str) -> Option<String>) -> bool {
    let moved = maker == "uv"
        && (base.env.iter().any(|(name, _)| UV_MOVES.iter().any(|moves| name == *moves))
            || assignments.iter().filter_map(|word| assigned_name(word)).any(|name| UV_MOVES.contains(&name)));
    !moved && locks(maker).iter().any(|lock| read_root_file(lock).is_some_and(|text| names_pytest(lock, &text)))
}

/// The root lock files that pin what `maker run` runs.
fn locks(maker: &str) -> &'static [&'static str] {
    match maker {
        "poetry" => &["poetry.lock"],
        "uv" => &["uv.lock"],
        "pipenv" => &["Pipfile.lock"],
        "pdm" => &["pdm.lock"],
        "rye" => &["requirements.lock", "requirements-dev.lock"],
        _ => &[],
    }
}

/// Whether the text of `lock` names the package pytest itself, never `pytest-cov` and the like: a `name = "pytest"`
/// line (or uv's inline `{ name = "pytest"`) in a TOML lock, a `"pytest":` key in `Pipfile.lock`, a `pytest==` line
/// in a rye lock.
fn names_pytest(lock: &str, text: &str) -> bool {
    text.lines().map(str::trim).any(|line| match lock {
        "Pipfile.lock" => line.starts_with("\"pytest\":"),
        "requirements.lock" | "requirements-dev.lock" => line.starts_with("pytest=="),
        _ => line == "name = \"pytest\"" || line.starts_with("{ name = \"pytest\""),
    })
}
