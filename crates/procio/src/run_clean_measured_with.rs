use std::cell::Cell;

use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::run_clean_watched::run_clean_watched;
use crate::run_report::RunReport;
use crate::watch_run::watch_run;
use crate::RunSpec;

pub(crate) fn run_clean_measured_with(
    spec: &RunSpec,
    clean: &CleanRun,
    started: &Cell<bool>,
) -> Measured<RunReport> {
    if crate::stop_requested() {
        return Measured { run: crate::not_launched::NOT_LAUNCHED, other_load: None };
    }
    run_clean_watched(spec, clean, |spec, child, start| {
        started.set(true);
        #[cfg(unix)]
        {
            watch_run(spec, child, start, &|| vec![])
        }
        #[cfg(windows)]
        {
            watch_run(spec, child, start)
        }
    })
}
