use super::flush_faults;
use std::io::Write;

pub(crate) fn log_on_stderr() {
    if let Some(line) = flush_faults(crate::call_elapsed::call_elapsed()) {
        let _ = writeln!(std::io::stderr(), "{line}");
    }
}
