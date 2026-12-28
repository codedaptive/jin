use super::{before_ending, flush_faults};

pub(crate) fn log_before_ending(lines: &mut Vec<String>) {
    if let Some(line) = flush_faults(crate::call_elapsed::call_elapsed()) {
        before_ending(lines, line);
    }
}
