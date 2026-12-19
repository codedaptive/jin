use cjin_rows::Row;
use std::collections::BTreeMap;
use std::path::Path;

pub(crate) fn add_folders(outside: &mut BTreeMap<String, String>, declared: Vec<Row>) {
    let folders: Vec<_> = declared.into_iter()
        .filter(|row| outside.keys().any(|p| *p != row.name && Path::new(p).starts_with(&row.name)))
        .map(|row| row.name)
        .collect();
    outside.extend(folders.into_iter().map(|name| (name, String::new())));
}

#[cfg(test)]
#[path = "add_folders_tests.rs"]
mod add_folders_tests;
