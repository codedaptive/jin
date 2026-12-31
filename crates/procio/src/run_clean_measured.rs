use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::run_clean_watched::run_clean_watched;
use crate::run_report::RunReport;
use crate::watch_run::watch_run;
use crate::RunSpec;

pub fn run_clean_measured(spec: &RunSpec, clean: &CleanRun) -> Measured<RunReport> {
    if crate::stop_requested() {
        return Measured { run: crate::not_launched::NOT_LAUNCHED, other_load: None };
    }
    #[cfg(unix)]
    let watch_run = |spec: &RunSpec, child: &mut std::process::Child, start| {
        watch_run(spec, child, start, &|| vec![], &mut Vec::new())
    };
    run_clean_watched(spec, clean, watch_run)
}
