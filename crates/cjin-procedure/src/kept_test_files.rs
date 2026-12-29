use cjin_cases::{FileRole, FileRoles};
use cjin_repo::FileStates;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn kept_test_files(roles: &BTreeMap<String, FileRoles>, states: &FileStates) -> BTreeSet<String> {
    let named = roles.values().flat_map(|files| files.0.keys()).filter(|path| !path.ends_with('/'));
    let present = states.0.iter().filter(|(_, state)| state.as_str() != ABSENT).map(|(path, _)| path);
    named.chain(present)
        .filter(|path| roles.values().any(|files| files.role_of(path) == Some(FileRole::TestFile)))
        .cloned().collect()
}
