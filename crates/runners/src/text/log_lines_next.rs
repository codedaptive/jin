//! `impl Iterator for LogLines`: the next line of a run's log.
//!
//! No sibling unit tests: proved by `run_log_lines_tests.rs` and `run_log_plain_lines_tests.rs`.

use std::cell::OnceCell;
use std::io::BufRead;

use super::log_lines::LogLines;

impl Iterator for LogLines<'_> {
    type Item = String;

    /// The next line, as `str::lines` splits text: at `\n`, a `\r` just before that `\n` removed, no empty line
    /// after a final `\n`. Each line read is decoded on its own with `String::from_utf8_lossy`, which gives what
    /// decoding the whole log would, since `\n` is one byte in UTF-8 and part of no other character. A pass without
    /// colour hands each line read, its newline kept, to its `PlainSplit`, which gives the lines of the whole log's
    /// text stripped. A read that fails ends the pass and is kept, the first one only, for `RunLog::error`.
    fn next(&mut self) -> Option<String> {
        let (reader, error) = (&mut self.reader, self.error);
        match self.plain.as_mut() {
            Some(plain) => plain.next_line(|| Some(String::from_utf8_lossy(&read_line(reader, error)?).into_owned())),
            None => read_line(reader, error).map(|bytes| {
                let line = bytes.strip_suffix(b"\n").map(|line| line.strip_suffix(b"\r").unwrap_or(line));
                String::from_utf8_lossy(line.unwrap_or(&bytes)).into_owned()
            }),
        }
    }
}

/// The next line's bytes, through its `\n` when there is one; `None` at the log's end or on a failed read, which
/// ends the pass and is kept in `error` if it is the first.
fn read_line(reader: &mut Option<Box<dyn BufRead + '_>>, error: &OnceCell<String>) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    match reader.as_mut()?.read_until(b'\n', &mut bytes) {
        Ok(0) => {
            *reader = None;
            None
        }
        Ok(_) => Some(bytes),
        Err(failure) => {
            *reader = None;
            let _ = error.set(failure.to_string());
            None
        }
    }
}
