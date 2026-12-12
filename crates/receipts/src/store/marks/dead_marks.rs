use std::fs;
use std::path::{Path, PathBuf};

use crate::directory::{is_json_file, sorted_entries};
use crate::key::ReceiptKey;
use crate::process::process_alive;

use super::layout::MARKS;
use super::StartMark;

/// The mark files under `<base>/marks/` for this check and key whose process is gone. A file that does not read
/// as a `StartMark` is not a mark.
pub(super) fn dead_marks(base: &Path, check_id: &str, key: &ReceiptKey) -> Vec<PathBuf> {
    sorted_entries(&base.join(MARKS))
        .into_iter()
        .filter(|path| is_json_file(path))
        .filter(|path| {
            fs::read(path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<StartMark>(&bytes).ok())
                .is_some_and(|mark| mark.check == check_id && &mark.key == key && !process_alive(mark.pid))
        })
        .collect()
}
