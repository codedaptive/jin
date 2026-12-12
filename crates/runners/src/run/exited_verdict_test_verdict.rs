use std::ffi::OsStr;
use std::io::{BufRead, Cursor};

use receipts::Outcome;

use super::exited_verdict::exited_verdict;
use super::reader::Reader;
use crate::text::RunLog;
use crate::TestEntry;

pub(super) const CARGO_ONE_FAILED: &str = "\nrunning 2 tests\ntest adds ... ok\ntest subtracts ... FAILED\n\n\
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

pub(super) fn verdict(
    reader: Reader,
    broken_when: &[String],
    code: i32,
    output: &str,
    results: Option<Result<String, String>>,
) -> (Outcome, Vec<TestEntry>) {
    let opened = results.map(|read| read.map(|text| -> Box<dyn BufRead> { Box::new(Cursor::new(text)) }));
    let log = RunLog::text(output);
    exited_verdict(reader, None, broken_when, Some(OsStr::new("/jin/cargo")), code, &log, opened, false)
}
