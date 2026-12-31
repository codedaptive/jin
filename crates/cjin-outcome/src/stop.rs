use crate::header::header;
use crate::running::running;
use crate::test_line::test_line;

pub(crate) fn stop(line: &str) -> bool {
    test_line(line) || header(line) || line == "failures:" || running(line)
}

#[cfg(test)]
#[path = "stop_tests.rs"]
mod tests;
