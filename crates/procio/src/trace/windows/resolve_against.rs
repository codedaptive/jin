use std::path::{Path, PathBuf};

use super::is_native_device::is_native_device;

pub(crate) fn resolve_against(cwd: Option<&str>, named: &str) -> PathBuf {
    let named = plain_path::plain(Path::new(named));
    if is_native_device(&named) {
        return named;
    }
    let path = named.to_string_lossy();
    if root(&path).is_some() {
        return named;
    }
    let Some(cwd) = cwd else { return PathBuf::new() };
    let dir = plain_path::plain(Path::new(cwd));
    let dir = dir.to_string_lossy();
    let Some(volume) = root(&dir) else { return PathBuf::new() };
    if path.starts_with(['\\', '/']) {
        return format!("{volume}{path}").into();
    }
    match drive_of(&path) {
        Some(drive) if drive_of(&dir).is_some_and(|own| own.eq_ignore_ascii_case(&drive)) => joined(&dir, &path[2..]),
        Some(_) => PathBuf::new(),
        None => joined(&dir, &path),
    }
}

fn joined(dir: &str, rest: &str) -> PathBuf {
    if dir.ends_with(['\\', '/']) {
        format!("{dir}{rest}").into()
    } else {
        format!(r"{dir}\{rest}").into()
    }
}

fn drive_of(path: &str) -> Option<char> {
    let mut chars = path.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic() => Some(letter),
        _ => None,
    }
}

fn root(path: &str) -> Option<&str> {
    if drive_of(path).is_some() {
        return path[2..].starts_with(['\\', '/']).then_some(&path[..2]);
    }
    let start = if path.starts_with(r"\\") || path.starts_with("//") {
        2
    } else if is_native_device(Path::new(path)) || path.starts_with(r"\??\") {
        1
    } else {
        return None;
    };
    let mut separators = path[start..].match_indices(['\\', '/']).map(|(i, _)| start + i);
    let server_end = separators.next()?;
    let share_end = separators.next().unwrap_or(path.len());
    (server_end > start && share_end > server_end + 1).then_some(&path[..share_end])
}
