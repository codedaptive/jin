/// Programs that start another program a later word names, each with a reader in `launched_at`: `uv run pytest`,
/// `uvx pytest`, `pipx run pytest`, `env X=1 pytest`.
/// `poetry`, `pipenv`, `pdm`, `hatch`, `rye` and `py` are not in the list: a run through them is left as written (see the
/// module docs).
const LAUNCHERS: &[&str] = &["uv", "uvx", "pipx", "env"];

/// Whether a program's base name is a Python launcher: it starts with `python` (`python`, `python3`, `python3.12`,
/// as in `python -m pytest`) or is one of `LAUNCHERS`.
pub(super) fn is_python_launcher(name: &str) -> bool {
    name.starts_with("python") || LAUNCHERS.contains(&name)
}
