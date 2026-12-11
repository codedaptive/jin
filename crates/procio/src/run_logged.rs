use crate::run_logged_measured::run_logged_measured;
use crate::run_report::RunReport;
use crate::RunSpec;

pub fn run_logged(spec: &RunSpec) -> RunReport {
    run_logged_measured(spec).run
}
