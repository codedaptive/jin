use crate::clean_run::CleanRun;
use crate::run_clean_measured::run_clean_measured;
use crate::run_report::RunReport;
use crate::RunSpec;

pub fn run_clean(spec: &RunSpec, clean: &CleanRun) -> RunReport {
    run_clean_measured(spec, clean).run
}
