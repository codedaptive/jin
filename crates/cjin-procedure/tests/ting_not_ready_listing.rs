// codechi:test zit
mod stand_ins;

use cjin_report::Report;
use cjin_runner::RunFault;
use cjin_ting::{NotReady, StopKind, TingError};
use stand_ins::Repo;

const TING: &str = "Ting not ready";
const TOLD: &str = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";

type Check = fn(&Report, &Result<(), RunFault>) -> bool;

fn reasons(report: &Report) -> Vec<&str> {
    report.faults.iter().map(|fault| fault.reason.as_str()).collect()
}

fn error(result: &Result<(), RunFault>) -> &str {
    result.as_ref().err().map_or("", RunFault::message)
}

fn ending(report: &Report, result: &Result<(), RunFault>) -> String {
    match result {
        Err(fault) => fault.message().to_owned(),
        Ok(()) => format!("{}:{}", report.exit, report.text()),
    }
}

fn a_failed_listing_with_ting_not_ready(row: usize) {
    let isolated = match row {
        1 => Some("faulting_with_told_ting"),
        2 => Some("faulting_with_bound_ting"),
        3 => Some("broken_with_told_ting"),
        6 => Some("faulting_root_before_bound_with_another_root_pending"),
        _ => None,
    };
    if let Some(test) = isolated {
        if !stand_ins::told_row_in_child(test, test) { return; }
    }
    let silent = || TingError::NotReady(NotReady::Silent(10));
    let told = || TingError::Stopped(StopKind::Told, TOLD.into());
    let rows: [(&str, &str, TingError, Check); 7] = [
        ("broken", "1:py:a", silent(), |report, result| {
            let error = error(result);
            error.starts_with("1:") && error.contains("a does not compile") && error.contains(TING)
                && reasons(report) == ["ting-not-ready"]
        }),
        ("faulting", "py:a", told(), |report, result| {
            let error = ending(report, result);
            report.exit == 4 && error.starts_with("4:") && error.contains("a listing")
                && error.lines().last().is_some_and(|line| line.contains("listing-timeout"))
                && report.findings.iter().any(|line| line.contains("told to stop")) && reasons(report) == ["listing-timeout"]
                && !error.contains(TING) && !report.text().contains(TING)
        }),
        ("faulting", "py:a", TingError::Stopped(StopKind::Bound, "ccting status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()), |report, result| {
            let error = ending(report, result);
            error.starts_with("4:") && error.contains("bound") && error.contains("a listing")
                && error.lines().last().is_some_and(|line| line.contains("listing-timeout"))
                && reasons(report) == ["listing-timeout"] && !reasons(report).contains(&"no-progress") && !error.contains(TING)
                && !report.text().contains(TING)
        }),
        ("broken", "1:py:a", told(), |report, result| {
            let error = error(result);
            error.starts_with("1:") && error.contains("a does not compile") && !error.contains(TING)
                && report.findings.iter().any(|line| line.contains("told to stop")) && reasons(report).is_empty()
        }),
        ("faulting", "py:a", silent(), |report, result| {
            let error = error(result);
            error.starts_with("4:") && error.contains("a listing")
                && error.lines().last().is_some_and(|line| line.contains("listing-timeout"))
                && report.refusal.as_deref().is_some_and(|text| text.contains("listing-timeout"))
                && reasons(report) == ["listing-timeout", "ting-not-ready"]
        }),
        ("stopping", "py:a", silent(), |report, result| {
            result.is_ok() && report.exit == 5 && reasons(report).is_empty()
                && report.findings.iter().any(|line| line.contains("listing was stopped"))
        }),
        ("faulting", "py:a", TingError::Stopped(StopKind::Bound, "ccting placement stopped at the bound".into()), |report, result| {
            let ending = ending(report, result);
            report.exit == 4 && ending.starts_with("4:")
                && ending.lines().last().is_some_and(|line| line.contains("listing-timeout"))
                && (ending.contains("bound") || report.text().contains("bound"))
                && reasons(report).contains(&"listing-timeout") && !reasons(report).contains(&"ting-not-ready")
        }),
    ];
    let (knob, source, placement, check) = &rows[row];
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    if row == 6 { repo.edit("b/src.py", "2"); }
    match *knob {
        "broken" => repo.broken = vec![(*source).into()],
        "faulting" => repo.faulting = vec![(*source).into()],
        _ => repo.stopping = vec![(*source).into()],
    }
    repo.stop_at_placement_told = matches!(placement, TingError::Stopped(StopKind::Told, _));
    repo.bound_at_placement = matches!(placement, TingError::Stopped(StopKind::Bound, _));
    repo.placement_error = Some(placement.clone());
    let (report, result) = repo.prove("zut", if row == 6 { None } else { Some("a") }, false, false);
    assert!(check(&report, &result) && report.ran.is_empty() && repo.peak.load(std::sync::atomic::Ordering::Relaxed) == 0,
        "{knob} {source} {placement}: exit {} faults {:?} {result:?}\n{}", report.exit, reasons(&report), report.text());
}

macro_rules! listing_rows {
    ($($name:ident: $row:expr),* $(,)?) => {
        $(#[test] fn $name() { a_failed_listing_with_ting_not_ready($row); })*
    };
}

listing_rows! {
    broken_with_silent_ting: 0,
    faulting_with_told_ting: 1,
    faulting_with_bound_ting: 2,
    broken_with_told_ting: 3,
    faulting_with_silent_ting: 4,
    stopped_listing_with_silent_ting: 5,
    faulting_root_before_bound_with_another_root_pending: 6,
}
