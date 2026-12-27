use cjin_rows::{ABSENT, DIRECTORY, UNREADABLE, UNREADABLE_NAMES};

pub(super) fn folder_form(state: String, names: impl FnOnce() -> String) -> String {
    if state != DIRECTORY {
        return state;
    }
    let listing = names();
    if listing.starts_with("names:") {
        return listing;
    }
    if listing.starts_with(UNREADABLE) {
        return UNREADABLE_NAMES.to_owned();
    }
    if listing == ABSENT {
        return listing;
    }
    state
}

#[cfg(test)]
#[path = "folder_form_tests.rs"]
mod folder_form_tests;
