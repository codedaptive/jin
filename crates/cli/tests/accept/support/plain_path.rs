use std::path::PathBuf;

/// `path` without Windows' verbatim prefix: `\\?\UNC\srv\share\a` becomes `\\srv\share\a` and `\\?\C:\a` becomes
/// `C:\a`. fs::canonicalize returns the verbatim form on Windows, and git, cmd and PowerShell do not take it (git
/// cannot make a work tree in it, PowerShell reads its `?` as a wildcard, cmd cannot find it). Any other path (a plain
/// one, a `\\?\Volume{...}` one with no plain form, one that is not UTF-8) comes back unchanged. The same text rules
/// on every platform.
pub fn plain_path(path: PathBuf) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path;
    };
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    match text.strip_prefix(r"\\?\") {
        Some(rest) if is_drive(rest) => PathBuf::from(rest),
        _ => path,
    }
}

/// Whether `text` starts with a drive letter and a colon (`C:`).
fn is_drive(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}
