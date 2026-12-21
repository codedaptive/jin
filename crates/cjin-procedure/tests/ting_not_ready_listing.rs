// codechi:test zit
mod stand_ins;

use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_ting::{NotReady, TingError};
use stand_ins::Repo;

const TING: &str = "Ting not ready, nothing run: Ting did not answer within 10 s";
const TING_FAULT: &str = "tool fault: ting-not-ready; slower path: the same command once ready";
const INTERNAL: &str = "tool fault: internal; slower path: the tests run by their own tool, without Jin";
const TOLD: &str = "ccting reach was ended because Jin was told to stop, with every process it started; nothing it printed was kept. The same command runs it again.";

type Check = fn(&Report, &Result<Proved, String>) -> bool;

fn reasons(report: &Report) -> Vec<&str> {
    report.faults.iter().map(|fault| fault.reason.as_str()).collect()
}

fn error(result: &Result<Proved, String>) -> &str {
    result.as_ref().err().map_or("", String::as_str)
}

#[test]
fn a_failed_listing_with_ting_not_ready() {
    let silent = || TingError::NotReady(NotReady::Silent(10));
    let told = || TingError::Other(TOLD.into());
    let rows: [(&str, &str, TingError, Check); 7] = [
        ("broken", "1:py:a", silent(), |report, result| {
            let error = error(result);
            error.starts_with("1:") && error.contains("a does not compile") && error.contains(TING)
                && reasons(report) == ["ting-not-ready"]
        }),
        ("broken", "py:a", silent(), |report, result| {
            let error = error(result);
            error.starts_with("4:") && error.contains("a does not compile") && error.contains(TING)
                && error.ends_with(INTERNAL) && reasons(report) == ["internal", "ting-not-ready"]
        }),
        ("broken", "py:a", told(), |report, result| {
            result.as_ref().is_ok_and(|proved| proved.launched == 0) && report.exit == 4 && report.stopped
                && report.text().contains(INTERNAL)
                && report.findings.iter().any(|line| line.contains(TOLD)) && reasons(report) == ["internal"]
                && !error(result).contains("Ting not ready") && !report.text().contains("Ting not ready")
                && report.text().contains("a does not compile")
        }),
        ("broken", "py:a", TingError::Other("ccting status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into()), |report, result| {
            let error = error(result);
            result.is_err() && cjin_runner::at_bound(error)
                && error.starts_with("4:the bound passed before the first test could be launched; 0 test runs started.")
                && !error.lines().next().unwrap_or("").contains("a does not compile")
                && error.ends_with(INTERNAL)
                && reasons(report) == ["internal"] && !error.contains("Ting not ready")
                && !report.text().contains("Ting not ready")
        }),
        ("broken", "1:py:a", told(), |report, result| {
            let error = error(result);
            error.starts_with("1:") && error.contains("a does not compile") && !error.contains("Ting not ready")
                && report.findings.iter().any(|line| line.contains(TOLD)) && reasons(report).is_empty()
        }),
        ("faulting", "py:a", silent(), |report, result| {
            error(result) == format!("4:{TING}\n{TING_FAULT}")
                && report.refusal.as_deref().is_some_and(|text| text.contains("listing-timeout"))
                && reasons(report) == ["listing-timeout", "ting-not-ready"]
        }),
        ("stopping", "py:a", silent(), |report, result| {
            result.as_ref().is_ok_and(|proved| proved.launched == 0) && report.exit == 5 && reasons(report).is_empty()
                && report.findings.iter().any(|line| line.contains("listing was stopped"))
        }),
    ];
    let mut failures = Vec::new();
    for (knob, source, placement, check) in rows {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        match knob {
            "broken" => repo.broken = vec![source.into()],
            "faulting" => repo.faulting = vec![source.into()],
            _ => repo.stopping = vec![source.into()],
        }
        let placement_text = placement.to_string();
        repo.placement_error = Some(placement);
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        if !check(&report, &result) || !report.ran.is_empty() || !repo.runs_seen.lock().unwrap().is_empty() {
            failures.push(format!("{knob} {source} {placement_text}: exit {} faults {:?} {result:?}\n{}", report.exit, reasons(&report), report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
