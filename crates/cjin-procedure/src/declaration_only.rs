//! A test file whose only edit is its declaration line (ruling 75).
use crate::World;

/// Whether `file` went from state `before` to state `now` (each as `FileStates` writes it) by its declaration line
/// alone: the line added or given another level, every other line the same (a file that declares none now is not
/// looked at). Such a file is not a new or
/// changed test file, so committing declarations selects nothing (ruling 75). The earlier bytes are git's blob for
/// `before`; the bytes now are the file on disk, or git's blob for `now` when the worktree leaves the file out. False
/// whenever either cannot be read, the file is new or gone, or its mode changed.
pub(crate) fn declaration_only(world: &World, file: &str, before: &str, now: &str) -> bool {
    let (old_id, old_mark) = split(before);
    let (new_id, new_mark) = split(now);
    if old_id.is_empty() || new_id.is_empty() || old_mark != new_mark || old_id == new_id {
        return false;
    }
    let Some(new) = std::fs::read(world.top.join(file)).ok().or_else(|| world.repo.blob(world.top, new_id)) else { return false };
    if !lines(&new).any(is_declaration) {
        return false;
    }
    let Some(old) = world.repo.blob(world.top, old_id) else { return false };
    lines(&old).filter(|l| !is_declaration(l)).eq(lines(&new).filter(|l| !is_declaration(l)))
}

/// A state's blob id and its mark (`+x`, `@`, `/`, or none); an absent file (`-`) has no id.
fn split(state: &str) -> (&str, &str) {
    let at = state.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(state.len());
    state.split_at(at)
}

/// The lines of `bytes`, each without its line end.
fn lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split(|b| *b == b'\n').map(|line| line.strip_suffix(b"\r").unwrap_or(line))
}

/// Whether `line` is a declaration: a `//` or `#` comment holding `codechi:test` and one word.
fn is_declaration(line: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(line) else { return false };
    let text = text.trim();
    let Some(rest) = text.strip_prefix("//").or_else(|| text.strip_prefix('#')) else { return false };
    let Some(word) = rest.trim_start().strip_prefix("codechi:test") else { return false };
    word.starts_with(char::is_whitespace) && word.split_whitespace().count() == 1
}
