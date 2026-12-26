use cjin_report::Report;

pub(crate) fn work_left(roots: &[String], report: &Report) -> bool {
    !roots.is_empty() || !report.pending.is_empty()
}
