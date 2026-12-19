use cjin_repo::FileStates;
use cjin_rows::{RowSource, ABSENT, DIRECTORY, STAT, UNCHECKED};

pub(crate) fn file_present(states: &FileStates, rows: &dyn RowSource, path: &str) -> Option<bool> {
    presence(states, &|file| rows.checked_now(STAT, file), path)
}

fn presence(states: &FileStates, stat: &dyn Fn(&str) -> String, path: &str) -> Option<bool> {
    let trimmed = path.trim_end_matches('/');
    let folder = [trimmed.to_string()];
    if states.file(trimmed) != ABSENT || states.0.iter().any(|(f, s)| s != ABSENT && crate::scope::within(&folder, f)) {
        return Some(true);
    }
    if path.ends_with('/') {
        return Some(false);
    }
    match stat(trimmed).as_str() {
        UNCHECKED => None,
        ABSENT | DIRECTORY => Some(false),
        _ => Some(true),
    }
}

#[cfg(test)]
#[path = "file_present_tests.rs"]
mod tests;
