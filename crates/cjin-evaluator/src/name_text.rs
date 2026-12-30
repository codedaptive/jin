use std::ffi::OsString;
use std::io;

pub(super) fn name_text(name: impl Into<OsString>) -> io::Result<String> {
    match name.into().into_string() {
        Ok(name) if !name.contains(char::REPLACEMENT_CHARACTER) => Ok(name),
        _ => Err(io::ErrorKind::InvalidData.into()),
    }
}

#[cfg(test)]
#[path = "name_text_tests.rs"]
mod name_text_tests;
