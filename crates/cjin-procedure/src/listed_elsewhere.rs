use crate::cases::Listed;
use std::collections::BTreeMap;

pub(crate) fn listed_elsewhere(listed: &BTreeMap<String, Vec<Listed>>, test: &str, belongs: &dyn Fn(&Listed) -> bool) -> bool {
    let mut found_file = false;
    for entry in listed.values().flatten().filter(|entry| entry.case.id == test && !entry.file.ends_with('/')) {
        if belongs(entry) {
            return false;
        }
        found_file = true;
    }
    found_file
}

#[cfg(test)]
#[path = "listed_elsewhere_tests.rs"]
mod tests;
