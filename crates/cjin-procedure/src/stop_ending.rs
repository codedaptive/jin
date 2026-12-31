use crate::stop::Stop;
use crate::Proved;
use cjin_report::Report;

pub(crate) fn stop_ending(stop: Option<Stop>, reason: &str, report: &mut Report) -> Option<Result<Proved, String>> {
    match stop? {
        Stop::Told => {
            *report = Report::default();
            report.exit = 5;
            report.total_unknown = true;
            report.stopped = true;
            report.not_run.push(format!("Jin was told to stop; 0 runs ended. Run the same command again to do the work. {reason}"));
            Some(Ok(Proved::default()))
        }
        Stop::Bound => Some(Err(format!(
            "4:the bound passed before the first test could be launched; 0 test runs started. {reason}"
        ))),
    }
}
