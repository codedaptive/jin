use super::line_numbers::line_numbers;
use cjin_store::OpenError;
use std::io::{Error, ErrorKind, Result as Listed};
use std::path::Path;

pub(crate) fn numbered_files(state: &Path, name: &str) -> Result<Vec<u32>, OpenError> {
    let unreadable = |e: Error| OpenError::Unreadable(format!("{}: {e}", state.display()));
    let entries = match std::fs::read_dir(state) {
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => return Ok(Vec::new()),
        entries => entries.map_err(unreadable)?,
    };
    let files = entries.map(|entry| Ok(entry?.file_name())).collect::<Listed<Vec<_>>>().map_err(unreadable)?;
    Ok(line_numbers(name, files.iter().filter_map(|file| file.to_str())))
}
