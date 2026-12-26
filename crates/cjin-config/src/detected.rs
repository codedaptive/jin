use crate::manifest_probe::manifest_probe;
use std::path::Path;

pub fn detected_runners(top: &Path) -> Vec<String> {
    let (mut tables, unclaimed) = manifest_probe(top);
    if let Some(first) = tables.first_mut() {
        first.insert_str(0, &unclaimed);
    }
    tables
}

#[cfg(all(test, unix))]
#[path = "detected_tests.rs"]
mod detected_tests;
