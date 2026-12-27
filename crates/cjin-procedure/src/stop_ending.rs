use crate::bound_line::bound_line;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::later_stop::later_stop;
use crate::name_wait_line::name_wait_line;
use crate::no_progress_met::no_progress_met;
use crate::nothing_saved::NOTHING_SAVED;
use cjin_cases::{ToolFault, NO_PROGRESS};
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
        _ if left => kept_stop(stop, bound_line(head, reason, launched, true, report), report),
        _ if report.stop_kind.is_empty() => report.exit = cjin_report::finish::exit_code(report),
        _ => {}
    }
    if stop == StopKind::Bound && left && is_ting_wait_line(reason) {
        name_wait_line(reason, report);
    }
}

fn reset_unstopped(report: &mut Report) {
    if report.exit == 1 || !report.stop_kind.is_empty() || no_progress_met(report) {
        return;
    }
    report.stop_line = None;
    report.stop_kept = None;
    report.exit = 0;
    report.findings.clear();
    report.refusal = None;
}

fn kept_stop(kind: StopKind, line: String, report: &mut Report) {
    report.total_unknown = true;
    if later_stop(report, kind, line) {
        report.exit = cjin_report::finish::exit_code(report);
    }
}

fn no_progress(stop: StopKind, head: Option<&str>, reason: &str, launched: usize, report: &mut Report) {
    let outranked = report.exit == 1 || report.stop_kind.iter().any(|kind| kind.is_real());
    let finding_only = outranked && stop == StopKind::Bound;
    let line = head.map(|head| bound_line(head, reason, launched, finding_only, report));
    if line.is_none() && !reason.is_empty() && !report.findings.iter().any(|finding| finding == reason) {
        report.findings.push(reason.to_owned());
    }
    report.total_unknown |= line.is_some();
    if finding_only {
        report.findings.extend(line);
        return;
    }
    if outranked {
        if let Some(line) = line {
            report.stop_kind.insert(stop);
            report.findings.push(line);
        }
    } else {
        report.findings.extend(line);
    }
    report.findings.push(format!("{launched}{NOTHING_SAVED}"));
    report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    if !outranked {
        report.exit = 4;
    }
}
