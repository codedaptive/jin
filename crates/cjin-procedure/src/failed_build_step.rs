use crate::level::Step;
use cjin_report::Report;
use cjin_runner::RunFault;

pub(crate) fn failed_build_step<T>(read: &Result<T, RunFault>, report: &mut Report, level: &str, id: &str) -> Option<Step> {
    let line = crate::found_failure::found_failure(read)?;
    crate::result_stop::result_stop(report, line);
    Some(Step::Blocked(format!("{level} did not hold in {id} (a build failed)")))
}
