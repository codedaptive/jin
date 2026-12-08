use checks::{Check, CheckFile, CheckIndex};

use super::check_definition_hash_with_index;

/// The one-shot form of check_definition_hash_with_index over `files`, the check files the check was read from (the
/// slice given to read_checks): it builds a CheckIndex per call, so for many checks over the same files build one
/// CheckIndex and call check_definition_hash_with_index.
pub fn check_definition_hash_with(check: &Check, files: &[CheckFile]) -> String {
    check_definition_hash_with_index(check, &CheckIndex::new(files))
}
