use crate::bound_line::bound_line;
use crate::is_ting_wait_line::is_ting_wait_line;
use crate::later_stop::later_stop;
use crate::no_progress_met::no_progress_met;
use crate::told_line::told_line;
use cjin_cases::{ToolFault, NO_PROGRESS};
use cjin_report::{Report, StopKind};

pub(crate) fn stop_ending(
    stop: StopKind, reason: &str, roots: &[String], launched: usize, ended: usize, saved: bool, report: &mut Report,
) {
    if launched == 0 && !saved && report.stop_kind.is_none() && !no_progress_met(report) {
        report.stop_line = None;
        report.stop_kind = None;
        report.stop_kept = None;
        report.exit = 0;
        report.findings.clear();
        report.refusal = None;
    }
    let left = !report.pending.is_empty() || !roots.is_empty();
    match stop {
        StopKind::Told => kept_stop(StopKind::Told, told_line(reason, ended), report),
        _ if !saved && !report.stop_kind.is_some_and(StopKind::is_ending) => {
            no_progress(left.then(|| bound_line(reason, roots, launched, false, report)), reason, launched, report);
        }
        _ if left => {
            if is_ting_wait_line(reason) {
                name_reason(reason, report);
            }
            kept_stop(StopKind::Bound, bound_line(reason, roots, launched, true, report), report);
        }
        _ if report.stop_kind.is_none() => report.exit = cjin_report::finish::exit_code(report),
        _ => {}
    }
}

fn kept_stop(kind: StopKind, line: String, report: &mut Report) {
    report.total_unknown = true;
    if later_stop(report, kind, line) {
        report.exit = cjin_report::finish::exit_code(report);
    }
}

fn name_reason(reason: &str, report: &mut Report) {
    if !reason.is_empty() && !report.findings.iter().any(|finding| finding == reason) {
        report.findings.push(reason.to_owned());
    }
}

fn no_progress(line: Option<String>, reason: &str, launched: usize, report: &mut Report) {
    let outranked = report.exit == 1 || report.stop_kind.is_some_and(StopKind::is_real);
    let wait_cut = is_ting_wait_line(reason);
    if line.is_none() || outranked && wait_cut {
        name_reason(reason, report);
    }
    if outranked {
        report.findings.extend(line);
    } else if let Some(line) = line {
        report.refusal = Some(if wait_cut { format!("{reason}\n{line}") } else { line });
    }
    report.findings.push(format!(
        "{launched} test runs started, and neither a finished test nor the whole listing of a root was saved."
    ));
    report.add_fault(ToolFault::new(NO_PROGRESS, "a longer --within, or none"));
    if !outranked {
        report.exit = 4;
    }
}
