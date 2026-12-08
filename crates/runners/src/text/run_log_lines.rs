//! `RunLog::lines`: a pass over a run's log, line by line.

use std::fs::File;
use std::io::{BufRead, BufReader};

use super::log_lines::LogLines;
use super::log_source::LogSource;
use super::run_log::RunLog;

impl RunLog<'_> {
    /// Each line of the log, from its start, read through a `BufReader` so only one line is held at a time: the
    /// lines `str::lines` gives the log's text, each decoded with `String::from_utf8_lossy`. Each call is a new
    /// pass. A file that cannot be opened gives no lines and a read that fails ends the pass early; either way the
    /// first such error is kept for `error`.
    pub fn lines(&self) -> LogLines<'_> {
        let reader: Option<Box<dyn BufRead + '_>> = match self.source {
            LogSource::Text(text) => Some(Box::new(text.as_bytes())),
            LogSource::File(path) => match File::open(path) {
                Ok(file) => Some(Box::new(BufReader::new(file))),
                Err(error) => {
                    let _ = self.error.set(error.to_string());
                    None
                }
            },
        };
        LogLines { reader, error: &self.error, plain: None }
    }
}
