//! `listed_folder`: what a FindFirstFileExW pattern names. No unit tests: the library is built only for Windows,
//! with no test harness; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

/// The folder a pattern lists when its last part holds a wildcard (`*`, `?`, or DOS's `<`, `>`, `"`): `src\*.rs`
/// lists `src`, `C:\*` lists `C:\`, `\*` lists `\`, `*` the current folder (`.`) and `C:*` the current folder on
/// drive C (`C:`). A pattern without one names the file it asks about, as named.
pub fn listed_folder(pattern: String) -> String {
    let cut = pattern.rfind(|c: char| c == '\\' || c == '/');
    let last = cut.map_or(pattern.as_str(), |at| pattern.get(at + 1..).unwrap_or_default());
    if !last.contains(|c: char| matches!(c, '*' | '?' | '<' | '>' | '"')) {
        return pattern;
    }
    let folder = match cut {
        Some(at) if pattern.get(..at).is_some_and(|head| head.ends_with(':')) => pattern.get(..=at),
        Some(0) => Some("\\"),
        Some(at) => pattern.get(..at),
        None if pattern.get(1..2) == Some(":") => pattern.get(..2),
        None => Some("."),
    };
    folder.unwrap_or(".").to_string()
}
