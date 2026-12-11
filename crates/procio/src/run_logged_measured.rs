use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::run_clean_measured::run_clean_measured;
use crate::run_report::RunReport;
use crate::RunSpec;

pub fn run_logged_measured(spec: &RunSpec) -> Measured<RunReport> {
    run_clean_measured(spec, &CleanRun::default())
}
