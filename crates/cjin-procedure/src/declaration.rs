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

/// Where a declaration goes, said wherever one is asked for (ruling 84).
pub const PLACE: &str = "on its first lines, before any code (an attribute such as #![cfg(unix)] is code)";

/// The exact line `file` (under `top`) adds on its first lines, before any code, in its language's comment, to
/// declare its level (ruling 84); when the file already holds `codechi:test` text that Ting did not record as its
/// declaration, on which line it is and that it must come before any code.
pub(crate) fn declaration(top: &std::path::Path, file: &str, levels: &[String]) -> String {
    let marker = comment_marker(file).unwrap_or("//");
    let mut line = format!("{file} declares no level. Add this line {PLACE}: {marker} codechi:test <level>, <level> one of {}.", levels.join(", "));
    let text = std::fs::read(top.join(file)).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
    if let Some(at) = text.lines().position(|l| l.contains("codechi:test")) {
        line.push_str(&format!(
            " It holds codechi:test on line {}, which Ting did not record as its declaration: the declaration must come before \
             any code, so move that line to the top.", at + 1
        ));
    }
    line
}
