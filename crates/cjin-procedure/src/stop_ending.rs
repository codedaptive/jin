use crate::bound_line::bound_line;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::later_stop::later_stop;
use crate::no_progress::no_progress;
use crate::no_progress_met::no_progress_met;
use cjin_report::{told_stop_line, Report, StopKind};

pub(crate) fn stop_ending(
    stop: StopKind, reason: &str, roots: &[String], launched: usize, ended: usize, saved: bool, report: &mut Report,
) {
    if stop != StopKind::PassedOver && launched == 0 && !saved {
        reset_unstopped(report);
    }
    if matches!(stop, StopKind::Bound | StopKind::PassedOver) {
        let tests: Vec<String> = report.pending.iter().map(|(case, _)| case.id.clone()).collect();
        report.add_bound_left(roots, tests);
    }
    let head = if stop == StopKind::PassedOver { cjin_cases::PASSED_OVER } else { cjin_report::ENDING_STARTS[1] };
    let left = report.bound_left_work();
    if stop == StopKind::Bound && left && is_ting_wait_line(reason) {
        report.add_finding(reason.to_owned());
    }
    match stop {
        StopKind::Told => {
            if !reason.is_empty() {
                report.add_finding(reason.to_owned());
            }
            kept_stop(StopKind::Told, told_stop_line(ended), report);
        }
        _ if !saved && !report.ending_held() => {
            no_progress(stop, left.then_some(head), reason, launched, report);
        }
        _ if left => kept_stop(stop, bound_line(head, reason, launched, false, report), report),
        _ if report.stop_kind.is_empty() => report.exit = cjin_report::finish::exit_code(report),
        _ => {}
    }
}

fn reset_unstopped(report: &mut Report) {
    if report.told || report.exit == 1 || !report.stop_kind.is_empty() || no_progress_met(report) {
        return;
    }
    report.stop_line = None;
    report.stop_kept = None;
    report.exit = 0;
    report.findings.clear();
    report.held_endings.clear();
    report.refusal = None;
    report.refusal_endings.clear();
}

fn kept_stop(kind: StopKind, line: String, report: &mut Report) {
    report.total_unknown = true;
    if later_stop(report, kind, line) {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
