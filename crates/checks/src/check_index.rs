//! The check files a caller read, each parsed at most once for every answer asked of them.

use std::cell::OnceCell;

use crate::parsed_file::ParsedFile;
use crate::CheckFile;

#[path = "check_index_receipts.rs"]
mod check_index_receipts;

/// Built once from the files a caller gives `read_checks`; parses each file at most once, on first use, and keeps
/// its parse and line index. Answers the checks, each check's cover positions and each measure's numbers from them.
pub struct CheckIndex<'a> {
    pub(crate) files: &'a [CheckFile],
    pub(crate) parsed: Vec<OnceCell<ParsedFile<'a>>>,
}
