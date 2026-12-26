use cjin_report::Report;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) fn ending_said(report: &Report, said: &AtomicBool) {
    if crate::ending_given::ending_given(report) {
        said.store(true, Ordering::Relaxed);
    }
}
