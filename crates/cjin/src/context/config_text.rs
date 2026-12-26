use super::config_fault;
use read_regular::{read_regular, PathRead};
use std::path::Path;

pub(crate) fn config_text(path: &Path) -> Result<Option<String>, String> {
    let what = match read_regular(path) {
        PathRead::Bytes { bytes, .. } => {
            return String::from_utf8(bytes).map(Some)
                .map_err(|e| config_fault(format!("{}: it is not UTF-8 text ({e}).", path.display())));
        }
        PathRead::Absent => return Ok(None),
        PathRead::Directory => "a folder",
        PathRead::Special => "a FIFO, a socket or a device",
        PathRead::Unreadable => "a file Jin may not read",
    };
    Err(config_fault(format!("{}: it is unreadable: it is {what} (rule 4.25).", path.display())))
}
