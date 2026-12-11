use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::directory::write_atomic;

use super::{replace_platform_line, run_log_path};

pub(crate) fn write_run_log(repo_root: &Path, tmp: &Path, check_id: &str, line: &str) -> io::Result<()> {
    let path = run_log_path(repo_root, check_id);
    let text = match fs::read(&path) {
        Ok(bytes) => String::from_utf8(bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    write_atomic(&path, replace_platform_line(&text, line).as_bytes(), tmp)
}
