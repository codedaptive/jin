use std::io::BufRead;

use super::reader::Reader;
use crate::text::RunLog;
use crate::TestTime;

pub(crate) fn exited_times<'a>(
    reader: Reader,
    counted: Option<Reader>,
    log: &'a RunLog<'a>,
    results: Option<Box<dyn BufRead + 'a>>,
) -> Vec<TestTime> {
    let (runner, results) = match reader.runner() {
        Some(runner) => (Some(runner), results),
        None => (counted.and_then(Reader::runner), None),
    };
    runner.and_then(|runner| runner.read_times).map_or_else(Vec::new, |read_times| read_times(log, results))
}
