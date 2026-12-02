/// Programs that start another program a later word names, each with a reader in `launched_at`: `uv run pytest`,
/// `uvx pytest`, `pipx run pytest`, `poetry run pytest`, `env X=1 pytest`.
/// `py` is not in the list: it waits for a Windows target, and a run through it is left as written.
const LAUNCHERS: &[&str] = &["uv", "uvx", "pipx", "poetry", "pipenv", "pdm", "hatch", "rye", "env"];

/// Whether a program's base name is a Python launcher: it starts with `python` (`python`, `python3`, `python3.12`,
/// as in `python -m pytest`) or is one of `LAUNCHERS`.
pub(super) fn is_python_launcher(name: &str) -> bool {
    name.starts_with("python") || LAUNCHERS.contains(&name)
}
