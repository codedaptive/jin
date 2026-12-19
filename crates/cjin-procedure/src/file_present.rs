use cjin_repo::FileStates;
use cjin_rows::ABSENT;

pub(crate) fn file_present(states: &FileStates, on_disk: &dyn Fn(&str) -> bool, path: &str) -> bool {
    let trimmed = path.trim_end_matches('/');
    let folder = [trimmed.to_string()];
    states.file(path) != ABSENT || on_disk(trimmed)
        || states.0.iter().any(|(f, s)| s != ABSENT && crate::scope::within(&folder, f))
}
