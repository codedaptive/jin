//! The line a test file adds to declare its level.

/// The exact line `file` adds at its top, in its language's comment, to declare its level.
pub(crate) fn declaration(file: &str, levels: &[String]) -> String {
    let hash = [".py", ".rb", ".sh", ".toml", ".yaml", ".yml", ".r", ".pl"].iter().any(|ext| file.ends_with(ext));
    let marker = if hash { "#" } else { "//" };
    format!("{file} declares no level. Add this line at its top: {marker} codechi:test <level>, <level> one of {}.", levels.join(", "))
}
