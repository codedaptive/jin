// codechi:test zut
use super::{ends_listing, name_outranked, sort};
use crate::listing_cut::ListingCut;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::{RunFault, StopKind};
use std::time::{Duration, Instant};

const FAULT: &str = "4:placement failed\ntool fault: tool-failed; slower path: retry placement";

#[derive(Debug, Default, PartialEq)]
struct Landed {
    stops: Vec<String>,
    later_end: Option<(StopKind, String)>,
    late: Vec<(String, u64)>,
    causes: Vec<String>,
}

#[test]
fn ends_listing_only_on_the_bound_or_a_told_stop() {
    let bound = cjin_runner::stopped_text("cargo metadata", Duration::ZERO, true, "");
    let told = cjin_runner::told_to_stop("cargo metadata");
    for (label, error, expected) in [
        ("the bound", RunFault::Stopped(StopKind::Bound, bound.clone()), true),
        ("a told stop that ended a run", RunFault::Stopped(StopKind::Ended, told.clone()), true),
        ("a told stop before anything started", RunFault::Stopped(StopKind::Refused, told.clone()), true),
        ("a tool fault", RunFault::Failed(FAULT.to_owned()), false),
        ("a tool fault that quotes a told stop", RunFault::Failed(format!("4:{told}\ntool fault: git; slower path: retry")), false),
        ("a failure in a told stop's words", RunFault::Failed(told), false),
        ("a found failure that quotes the bound", RunFault::Failed(format!("1:{bound}")), false),
        ("an error that names no fault", RunFault::Failed("4:boom".to_owned()), false),
    ] {
        assert_eq!(ends_listing(&error), expected, "{label}");
    }
}

#[test]
fn name_outranked_names_what_an_earlier_stop_outranks_once() {
    for (label, error, before, faults, findings) in [
        ("a fault with its cause", FAULT, vec![], vec!["tool-failed"], vec!["placement failed"]),
        ("a cause already named", FAULT, vec!["placement failed"], vec!["tool-failed"], vec!["placement failed"]),
        ("an error that names no fault", "4:boom", vec![], vec!["internal"], vec!["boom"]),
        ("a second stop", "1:b does not compile", vec![], vec![], vec!["b does not compile"]),
    ] {
        let mut report = Report { findings: before.into_iter().map(String::from).collect(), ..Report::default() };
        name_outranked(Instant::now(), RunFault::Failed(error.to_owned()), &mut report);
        let named: Vec<&str> = report.faults.iter().map(|fault| fault.reason.as_str()).collect();
        assert_eq!(named, faults, "{label}");
        let late: Vec<&str> = report.late_faults.iter().map(|late| late.fault.reason.as_str()).collect();
        assert_eq!(late, faults, "{label}");
        assert_eq!(report.findings, findings, "{label}");
    }
}

#[test]
fn name_outranked_keeps_the_moment_the_fault_was_met() {
    let met = Instant::now() + Duration::from_secs(5);
    let mut report = Report::default();
    name_outranked(met, RunFault::Failed(FAULT.to_owned()), &mut report);
    assert_eq!(report.late_faults, [LateFault { fault: ToolFault::new("tool-failed", "retry placement"), met }]);
}

#[test]
fn sort_places_each_error_met_after_the_cut_by_its_kind() {
    let bound = (StopKind::Bound, cjin_runner::stopped_text("a listing", Duration::ZERO, true, ""));
    let told = (StopKind::Ended, cjin_runner::told_to_stop("x"));
    let stop = |(kind, text): &(StopKind, String)| RunFault::Stopped(*kind, text.clone());
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let base = Instant::now();
    for (label, end, error, expected) in [
        ("a fault", &bound, failed(FAULT),
            Landed { late: vec![("tool-failed".into(), 6)], causes: vec!["placement failed".into()], ..Landed::default() }),
        ("an error that names no fault", &bound, failed("4:boom"),
            Landed { late: vec![("internal".into(), 6)], causes: vec!["boom".into()], ..Landed::default() }),
        ("a Ting error", &bound, failed("ting:no answer"),
            Landed { late: vec![("ting-not-ready".into(), 6)], causes: vec!["Ting not ready, nothing run: no answer".into()], ..Landed::default() }),
        ("a found failure", &bound, failed("1:x"), Landed { stops: vec!["1:x".into()], ..Landed::default() }),
        ("the bound after a told stop", &told, stop(&bound), Landed { later_end: Some(bound.clone()), ..Landed::default() }),
        ("a told stop after the bound", &bound, stop(&told), Landed { later_end: Some(told.clone()), ..Landed::default() }),
        ("a told stop from Ting after the bound", &bound, RunFault::Stopped(StopKind::Ended, "ting:reach was ended".to_owned()),
            Landed { later_end: Some((StopKind::Ended, "reach was ended".to_owned())), ..Landed::default() }),
        ("a told stop again, before anything started", &told, RunFault::Stopped(StopKind::Refused, "y".to_owned()), Landed::default()),
        ("the bound again", &bound, stop(&bound), Landed::default()),
    ] {
        let mut cut = ListingCut { end: Some(end.clone()), ..ListingCut::default() };
        sort(base + Duration::from_secs(6), error, &mut cut);
        let landed = Landed {
            stops: cut.stops, later_end: cut.later_end, causes: cut.causes,
            late: cut.late.into_iter().map(|late| (late.fault.reason, late.met.duration_since(base).as_secs())).collect(),
        };
        assert_eq!(landed, expected, "{label}");
    }
}
