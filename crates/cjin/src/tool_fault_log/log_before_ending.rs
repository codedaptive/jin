use super::{before_ending, flush_faults};
use cjin_report::Report;

pub(crate) fn log_before_ending(report: &mut Report) {
    if let Some(line) = flush_faults(crate::call_elapsed::call_elapsed()) {
        before_ending(report, line);
    }
}
