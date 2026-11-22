/// Programs that start another program named later in the run: `uv run pytest`, `env X=1 pytest`.
const LAUNCHERS: &[&str] = &["py", "uv", "uvx", "poetry", "pipenv", "pdm", "hatch", "rye", "pipx", "env"];

/// Whether a program's base name is a Python launcher: it starts with `python` (`python`, `python3`, `python3.12`,
/// as in `python -m pytest`) or is one of `LAUNCHERS`.
pub(super) fn is_python_launcher(name: &str) -> bool {
    name.starts_with("python") || LAUNCHERS.contains(&name)
}
