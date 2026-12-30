use super::name_text::name_text;
use read_regular::PathShape;
use std::ffi::OsString;
use std::io;
use std::path::Path;

pub(super) fn folder_entries(dir: &Path) -> io::Result<impl Iterator<Item = io::Result<String>>> {
    if matches!(read_regular::shape(dir), PathShape::Special | PathShape::Regular) {
        return Err(io::ErrorKind::Other.into());
    }
    Ok(std::fs::read_dir(dir)?.map(|entry| entry_name(entry.map(|entry| entry.file_name()))))
}

fn entry_name(name: io::Result<OsString>) -> io::Result<String> {
    name_text(name?)
}

#[cfg(test)]
#[path = "folder_entries_tests.rs"]
mod folder_entries_tests;
