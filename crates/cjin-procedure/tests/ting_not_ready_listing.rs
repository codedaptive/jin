// codechi:test zit
mod stand_ins;

use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_ting::{NotReady, TingError};
use stand_ins::Repo;

const TING: &str = "Ting not ready, nothing run: Ting did not answer within 10 s";
const TING_FAULT: &str = "tool fault: ting-not-ready; slower path: the same command once ready";

type Check = fn(&Report, &Result<Proved, String>) -> bool;

fn reasons(report: &Report) -> Vec<&str> {
    report.faults.iter().map(|fault| fault.reason.as_str()).collect()
}

fn error(result: &Result<Proved, String>) -> &str {
    result.as_ref().err().map_or("", String::as_str)
}

#[test]
fn a_failed_listing_with_ting_not_ready() {
    let rows: [(&str, &str, Check); 4] = [
        ("broken", "1:py:a", |report, result| {
            let error = error(result);
            error.starts_with("1:") && error.contains("a does not compile") && error.contains(TING)
                && reasons(report) == ["ting-not-ready"]
        }),
        ("broken", "py:a", |report, result| {
            let error = error(result);
            error.starts_with("4:") && error.contains("a does not compile") && error.contains(TING)
                && error.ends_with(TING_FAULT) && reasons(report) == ["ting-not-ready", "internal"]
        }),
        ("faulting", "py:a", |report, result| {
            error(result) == format!("4:{TING}\n{TING_FAULT}")
                && report.refusal.as_deref().is_some_and(|text| text.contains("listing-timeout"))
                && reasons(report) == ["listing-timeout"]
        }),
        ("stopping", "py:a", |report, result| {
            result.as_ref().is_ok_and(|proved| proved.launched == 0) && report.exit == 5 && reasons(report).is_empty()
                && report.findings.iter().any(|line| line.contains("listing was stopped"))
        }),
    ];
    let mut failures = Vec::new();
    for (knob, source, check) in rows {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        match knob {
            "broken" => repo.broken = vec![source.into()],
            "faulting" => repo.faulting = vec![source.into()],
            _ => repo.stopping = vec![source.into()],
        }
        repo.placement_error = Some(TingError::NotReady(NotReady::Silent(10)));
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        if !check(&report, &result) || !report.ran.is_empty() || !repo.runs_seen.lock().unwrap().is_empty() {
            failures.push(format!("{knob} {source}: exit {} faults {:?} {result:?}\n{}", report.exit, reasons(&report), report.text()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
