use crate::clean_run::CleanRun;
use crate::run_traced_measured::run_traced_measured;
use crate::traced_run::TracedRun;
use crate::RunSpec;

pub fn run_traced(spec: &RunSpec, clean: &CleanRun) -> TracedRun {
    run_traced_measured(spec, clean).run
}
