use crate::Proved;
use cjin_report::Report;

pub(crate) fn stop_ending(reason: &str, report: &mut Report) -> Option<Proved> {
    if !reason.contains("because Jin was told to stop") {
        return None;
    }
    *report = Report {
        default_base: report.default_base.take(),
        exit: 5,
        total_unknown: true,
        not_run: vec![format!("Jin was told to stop; 1 run ended. Run the same command again to do the work. {reason}")],
        ..Report::default()
    };
    Some(Proved::default())
}
