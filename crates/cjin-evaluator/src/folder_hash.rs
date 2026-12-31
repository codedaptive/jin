use cjin_rows::{DIRECTORY, UNREADABLE_NAMES};

pub(super) fn folder_hash(hash: &str) -> bool {
    hash == DIRECTORY || hash.starts_with("names:") || hash.starts_with(UNREADABLE_NAMES)
}

#[cfg(test)]
#[path = "folder_hash_tests.rs"]
mod folder_hash_tests;
