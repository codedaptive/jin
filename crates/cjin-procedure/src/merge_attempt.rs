use crate::note_stop::note_stop;
use crate::push_once::push_once;
use crate::record_fault::record_fault;
use crate::stop::Stop;
use crate::stopped::stopped;
use crate::wide_reason::TING;
use cjin_report::Report;
use std::collections::HashSet;

pub(crate) fn merge_attempt(
    mut met: Report, error: Option<String>, met_stop: Option<(Stop, String)>, ok: bool, report: &mut Report,
) {
    merge_work(&mut met, report);
    let completed = ok && report.remaining == 0 && !report.findings.iter().any(|line| stopped(line));
    if let Some((_, reason)) = met_stop {
        if completed {
            push_once(&mut report.findings, reason);
        } else {
            note_stop(&mut report.not_run, &reason);
        }
    } else {
        for line in met.not_run.drain(..) {
            push_once(&mut report.not_run, line);
        }
    }
    let build_failed = merge_error(&mut met, error);
    for fault in std::mem::take(&mut report.faults) {
        met.add_fault(fault);
    }
    report.faults = met.faults;
    report.build_failed |= met.build_failed;
    for finding in met.findings {
        if !completed && stopped(&finding) {
            note_stop(&mut report.not_run, &finding);
        } else {
            push_once(&mut report.findings, finding);
        }
    }
    if ok {
        report.exit = if build_failed { 1 } else { cjin_report::finish::exit_code(report) };
    }
}

fn merge_error(met: &mut Report, error: Option<String>) -> bool {
    let Some(error) = error else { return false };
    match error.trim_start_matches(TING).strip_prefix("1:") {
        Some(build) if cjin_store::Unusable::of(build).is_none() => {
            met.findings.push(cjin_report::bound_message(build.trim_start_matches(TING).trim()));
            return true;
        }
        Some(_) => {}
        None => record_fault(met, &error),
    }
    false
}

fn merge_work(met: &mut Report, report: &mut Report) {
    let mut ids: HashSet<_> = report.ran.iter().map(|run| run.case.id.clone()).collect();
    let first = report.ran.len();
    report.ran.extend(met.ran.drain(..).filter(|run| ids.insert(run.case.id.clone())));
    let mut added: HashSet<_> = report.ran[first..].iter().map(|run| run.case.id.as_str()).collect();
    let before = report.pending.len();
    report.pending.retain(|(case, _)| !added.remove(case.id.as_str()));
    report.inventory += added.len();
    if report.pending.len() != before {
        report.remaining = report.pending.len();
    }
}
