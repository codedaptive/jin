use std::ffi::OsStr;
use std::io::{BufRead, Cursor};

use receipts::Outcome;

use super::exited_verdict::exited_verdict;
use super::reader::Reader;
use crate::text::RunLog;
use crate::TestEntry;

pub(super) fn read(
    reader: Reader,
    counted: Option<Reader>,
    code: i32,
    output: &str,
    results: Option<&str>,
    slashes: bool,
) -> (Outcome, Vec<TestEntry>) {
    let log = RunLog::text(output);
    let opened = results.map(|text| -> Result<Box<dyn BufRead>, String> {
        Ok(Box::new(Cursor::new(text.to_string())))
    });
    exited_verdict(reader, counted, &[], Some(OsStr::new("/jin/cargo")), code, &log, opened, slashes)
}
