use super::launched_at::launched_at;

/// Where `tool` is started in a check's `run` words: 0 when the program (the first word) is the tool by its base name
/// (`pytest`, `.venv/bin/pytest`); else, when `is_launcher` holds for the program's base name, the word that launcher
/// starts (`launched_at`: `python -m pytest`, `uv run --frozen pytest`), followed through launchers that start
/// launchers (`env uv run pytest`) until a word is the tool. None when a word on that path is neither the tool nor a
/// launcher, when a launcher has no reader or is written in a form its reader cannot read for certain, and for an
/// empty run: the run is then left as written, since a tool-shaped word anywhere else is not the tool. In
/// `env make go test` env starts make and `go` is a make target; in `python script.py pytest` python starts the
/// script. Giving such a word the tool's flags breaks the run: make reads `-v` as `--version`, `-t` as touch and
/// `-n…` as a dry run, and exits 0 having run no test.
pub(crate) fn tool_at(run: &[String], tool: &str, is_launcher: fn(&str) -> bool) -> Option<usize> {
    let mut at = 0;
    loop {
        let name = base_name(run.get(at)?);
        if name == tool {
            return Some(at);
        }
        if !is_launcher(name) {
            return None;
        }
        at = launched_at(run, at)?;
    }
}

/// The word after its last `/`.
fn base_name(word: &str) -> &str {
    word.rsplit_once('/').map_or(word, |(_, base)| base)
}
