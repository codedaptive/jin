use std::cell::Cell;

use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::run_clean_measured_with::run_clean_measured_with;
use crate::run_report::RunReport;
use crate::RunSpec;

pub fn run_clean_measured(spec: &RunSpec, clean: &CleanRun) -> Measured<RunReport> {
    run_clean_measured_with(spec, clean, &Cell::new(false))
}
