// codechi:test zut
use super::ranked;
use crate::{failure::Failure, stop_met::StopMet, Launch};
use cjin_cases::ToolFault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind::{self, Bound, PassedOver, Refused}};
use std::time::{Duration, Instant};

fn tool(at: Instant) -> Failure {
    Failure { line: "4:A".into(), at: Some(at), fault: Some(ToolFault::internal()) }
}

fn no_temp() -> String {
    let (fault, cause) = ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
    fault.error(&cause)
}

fn build() -> Failure {
    Failure { line: "1:A".into(), at: None, fault: None }
}

#[test]
fn the_fault_met_first_stands_whatever_its_place_in_the_list() {
    let first = Instant::now() - Duration::from_secs(2);
    let later = first + Duration::from_secs(1);
    let named = |line: &str, at| Failure { line: line.into(), at: Some(at), fault: Some(ToolFault::internal()) };
    let no_temp = no_temp();
    for (label, failures, expected) in [
        ("later listed first", vec![named("4:B", later), named("4:A", first)], "4:A"),
        ("earlier listed first", vec![named("4:A", first), named("4:B", later)], "4:A"),
        ("a failed build over both", vec![named("4:A", first), build(), named("4:B", later)], "1:A"),
        ("a tie goes to no-temp-folder listed second", vec![named("4:A", first), named(&no_temp, first)], no_temp.as_str()),
        ("a tie keeps no-temp-folder listed first", vec![named(&no_temp, first), named("4:A", first)], no_temp.as_str()),
        ("a tie of other faults keeps the first listed", vec![named("4:A", first), named("4:B", first)], "4:A"),
        ("store not ready does not win a tie", vec![named("4:A", first), named("4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", first)], "4:A"),
    ] {
        let result = ranked(&mut Launch::default(), &mut Report::default(), &StopMet::default(), None,
            failures, (None, None, Instant::now()));
        assert_eq!(result, Err(RunFault::Failed(expected.into())), "{label}");
    }
}

#[test]
fn a_passed_over_file_does_not_outrank_a_fatal() {
    let mut launch = Launch::default();
    let mut report = Report::default();
    let at = Instant::now();
    let result = ranked(&mut launch, &mut report, &StopMet::default(), Some(PassedOver),
        vec![tool(at)], (None, None, at));
    assert_eq!(result, Err(RunFault::Failed("4:A".into())));
    assert!(matches!(launch.end, Some(RunFault::Stopped(PassedOver, _))));
    assert_eq!(report.faults, vec![ToolFault::internal()]);
}

#[test]
fn only_a_real_end_supersedes_passed_over_after_a_failure() {
    let at = Instant::now();
    let before = at + Duration::from_secs(1);
    let deadline = at + Duration::from_secs(2);
    let after = at + Duration::from_secs(3);
    for (stop, told, now, expected) in [
        (Some(PassedOver), None, after, Bound),
        (Some(PassedOver), None, before, PassedOver),
        (Some(PassedOver), Some(at + Duration::from_millis(500)), before, Refused),
        (None, None, after, Bound),
        (Some(Bound), Some(before), after, Bound),
        (Some(Refused), None, after, Refused),
    ] {
        let mut launch = Launch::default();
        let result = ranked(&mut launch, &mut Report::default(), &StopMet::default(),
            stop, vec![tool(at)], (Some(deadline), told, now));
        assert_eq!(result, Err(RunFault::Failed("4:A".into())), "{stop:?} -> {expected:?}");
        assert!(matches!(launch.end, Some(RunFault::Stopped(kind, _)) if kind == expected),
            "{stop:?} -> {expected:?}, got {:?}", launch.end);
    }
}

#[test]
fn a_fault_met_at_the_end_ranks_below_it_while_a_failed_build_stands() {
    let deadline = Instant::now();
    let now = deadline + Duration::from_secs(1);
    for (label, failures, expected, end) in [
        ("tool at the bound", vec![tool(deadline)], Err(Bound), None),
        ("tool after the bound", vec![tool(now)], Err(Bound), None),
        ("tool, then a failed build", vec![tool(deadline), build()], Ok("1:A"), Some(Bound)),
        ("tool before the bound, then a failed build", vec![tool(deadline - Duration::from_secs(1)), build()],
            Ok("1:A"), Some(Bound)),
        ("tool before the bound alone", vec![tool(deadline - Duration::from_secs(1))], Ok("4:A"), Some(Bound)),
        ("a failed build alone", vec![build()], Ok("1:A"), Some(Bound)),
    ] {
        let mut launch = Launch::default();
        let mut report = Report::default();
        let tools = failures.iter().filter(|failure| failure.fault.is_some()).count();
        let result = ranked(&mut launch, &mut report, &StopMet::default(), Some(Bound),
            failures, (Some(deadline), None, now));
        match expected {
            Ok(line) => assert_eq!(result, Err(RunFault::Failed(line.into())), "{label}"),
            Err(kind) => assert!(matches!(&result, Err(RunFault::Stopped(stop, _)) if *stop == kind), "{label}: {result:?}"),
        }
        assert_eq!(launch.end.as_ref().map(|end| matches!(end, RunFault::Stopped(kind, _) if *kind == Bound)),
            end.map(|_: StopKind| true), "{label}");
        assert_eq!(report.faults.iter().filter(|fault| fault.reason == "internal").count(), tools, "{label}");
    }
}
