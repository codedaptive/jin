/// Where `tool` is started in a check's `run` words: 0 when the program (the first word) is the tool by its base name
/// (`pytest`, `.venv/bin/pytest`); else, when `is_launcher` holds for the program's base name, the first later word
/// whose base name is `tool` (`python -m pytest`, `uv run --frozen pytest`); else None, as for an empty run.
/// Under any other program a word named like the tool is not the tool but a make target, a tox environment or a
/// script name, and giving it the tool's flags breaks the run: make reads `-v` as `--version`, `-t` as touch and
/// `-n…` as a dry run.
pub(crate) fn tool_at(run: &[String], tool: &str, is_launcher: fn(&str) -> bool) -> Option<usize> {
    let program = base_name(run.first()?);
    if program == tool {
        return Some(0);
    }
    if !is_launcher(program) {
        return None;
    }
    run.iter().skip(1).position(|word| base_name(word) == tool).map(|at| at + 1)
}

/// The word after its last `/`.
fn base_name(word: &str) -> &str {
    word.rsplit_once('/').map_or(word, |(_, base)| base)
}
