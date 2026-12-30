use super::config_fault;
use read_regular::{read_regular, PathRead};
use std::path::Path;

pub(crate) fn config_text(path: &Path) -> Result<Option<String>, String> {
    text_at(path).map_err(|what| config_fault(format!("{}: {what}", path.display())))
}

pub(super) fn text_at(path: &Path) -> Result<Option<String>, String> {
    let what = match read_regular(path) {
        PathRead::Bytes { bytes, .. } => {
            return String::from_utf8(bytes).map(Some).map_err(|e| format!("it is not UTF-8 text ({e})."));
        }
        PathRead::Absent => return Ok(None),
        PathRead::Directory => "a folder",
        PathRead::Special => "a FIFO, a socket or a device",
        PathRead::Unreadable => "a file Jin may not read",
    };
    Err(format!("it is unreadable: it is {what} (rule 4.25)."))
}
