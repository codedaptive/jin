use crate::UNREADABLE;

pub fn is_unreadable(hash: &str) -> bool {
    hash.starts_with(UNREADABLE)
}

#[cfg(test)]
#[path = "is_unreadable_tests.rs"]
mod is_unreadable_tests;
