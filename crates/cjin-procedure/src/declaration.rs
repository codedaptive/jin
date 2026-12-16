//! The line a test file adds to declare its level, in its language's comment form.

/// The comment marker of `file`'s language, by its extension: `//` (Rust, Swift, the C family, Go, Java, Kotlin,
/// Scala, Dart, JavaScript and TypeScript) or `#` (Python, Ruby, shell, R, Perl, Elixir, TOML, YAML). None for a
/// language Jin does not know.
pub fn comment_marker(file: &str) -> Option<&'static str> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let ext = name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase())?;
    let slashes = ["rs", "swift", "c", "h", "cc", "cpp", "cxx", "hpp", "m", "mm", "cs", "go", "java", "kt", "kts", "scala",
        "dart", "js", "jsx", "mjs", "cjs", "ts", "tsx", "mts", "cts"];
    let hash = ["py", "pyi", "rb", "sh", "bash", "r", "pl", "ex", "exs", "toml", "yaml", "yml"];
    if slashes.contains(&ext.as_str()) {
        Some("//")
    } else if hash.contains(&ext.as_str()) {
        Some("#")
    } else {
        None
    }
}

/// The declaration line of a test of `level` in `file` (`// codechi:test zut`), or None for a language Jin does not
/// know.
pub fn declaration_line(file: &str, level: &str) -> Option<String> {
    comment_marker(file).map(|marker| format!("{marker} codechi:test {level}"))
}

/// The exact line `file` adds at its top, in its language's comment, to declare its level.
pub(crate) fn declaration(file: &str, levels: &[String]) -> String {
    let marker = comment_marker(file).unwrap_or("//");
    format!("{file} declares no level. Add this line at its top: {marker} codechi:test <level>, <level> one of {}.", levels.join(", "))
}
