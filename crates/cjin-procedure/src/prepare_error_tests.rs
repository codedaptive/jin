// codechi:test zut
use crate::prepare_error::prepare_error;
use cjin_report::Report;
use cjin_rows::Reason;
use cjin_runner::{Ending, MetFault, RunError, RunFault, StopKind, UnknownMessage};
use std::time::Instant;

fn check_prepare_error(case: u8) {
    let fault = MetFault::new("cargo", "build", "wait failed", "wait-error", Instant::now());
    let spawn = MetFault::new("cargo", "test", "spawn failed", "spawn-error", Instant::now());
    let failed = |text: &str| RunFault::Failed(text.to_owned());
    let stopped = |kind: StopKind, text: &str| RunFault::Stopped(kind, text.to_owned());
    let (error, returned, expected) = match case {
        0 => (RunError::from(Ending::Bounded { message: "bounded with fault".into(), stop: StopKind::Bound }).with_kept(vec![]).with_fault(Some(fault.clone())),
            stopped(StopKind::Bound, "bounded with fault"), vec![fault.fault]),
        1 => (RunError::from(Ending::Bounded { message: "bounded without fault".into(), stop: StopKind::Bound }).with_kept(vec![]).with_fault(None),
            stopped(StopKind::Bound, "bounded without fault"), vec![]),
        2 => (RunError::from(Ending::Fatal("x".into())), failed("x"), vec![]),
        3 => (RunError::from(Ending::Learned(vec!["x".into()])), failed(&cjin_cases::ToolFault::internal().line()), vec![]),
        4 => (RunError::from(Ending::Partial).with_kept(vec![]), failed(&cjin_cases::ToolFault::internal().line()), vec![]),
        5 => (RunError::from(Ending::Bounded { message: "told".into(), stop: StopKind::Ended }).with_kept(vec![]).with_fault(None),
            stopped(StopKind::Ended, "told"), vec![]),
        6 => (RunError::from(Ending::NeverStarted { message: "not started".into(), stop: StopKind::Refused }).with_fault(None),
            stopped(StopKind::Refused, "not started"), vec![]),
        7 => (RunError::from(Ending::NeverStarted { message: "bound before start".into(), stop: StopKind::Bound }).with_fault(Some(spawn.clone())),
            stopped(StopKind::Bound, "bound before start"), vec![spawn.fault]),
        8 => (RunError::from(Ending::Unfinished { message: "prepare unfinished".into() }).with_kept(vec![]).with_fault(Some(fault.clone())),
            failed("prepare unfinished"), vec![fault.fault]),
        9 => (RunError::from(Ending::Unfinished { message: "prepare unfinished without fault".into() }).with_kept(vec![]).with_fault(None),
            failed("prepare unfinished without fault"), vec![]),
        10 => (RunError::from(Ending::Fatal("tool text".into())).with_fault(Some(fault.clone())),
            failed("tool text"), vec![fault.fault]),
        11 => (RunError::from(Ending::Unknown { message: UnknownMessage::build("py:t", "unknown test py:x\nmore\n"), reason: Reason::Unclear }),
            failed("unknown test py:t"), vec![]),
        12 => (RunError::from(Ending::Unknown {
            message: UnknownMessage::build("py:t", &(1..=60).map(|n| format!("line {n}\n")).collect::<String>()),
            reason: Reason::Unclear,
        }), failed("unknown test py:t"), vec![]),
        13 => (RunError::from(Ending::Unknown { message: UnknownMessage::build("py:t", ""), reason: Reason::Unclear }),
            failed("unknown test py:t"), vec![]),
        14 => (RunError::from(Ending::Unknown { message: UnknownMessage::build("py:t", "the bound passed. cut"), reason: Reason::Unclear }),
            failed("unknown test py:t"), vec![]),
        15 => (RunError::from(Ending::LeftOut("a/data.txt".into(), Instant::now())), failed("a/data.txt"), vec![]),
        _ => unreachable!(),
    };
    let mut report = Report::default();
    assert_eq!(prepare_error(error, &mut report), returned);
    assert_eq!(report.faults, expected);
    assert!(report.late_faults.is_empty());
    if case == 8 || case == 10 {
        assert_eq!(report.findings, vec!["cargo: build: wait failed"]);
    } else if case == 9 {
        assert!(report.findings.is_empty());
    } else if case == 11 {
        assert_eq!(report.findings, vec!["unknown test py:t\nunknown test py:x\nmore"]);
    } else if case == 12 {
        assert_eq!(report.findings, vec![concat!(
            "unknown test py:t\n10 earlier lines (71 bytes) not shown\n",
            "line 11\nline 12\nline 13\nline 14\nline 15\nline 16\nline 17\nline 18\nline 19\nline 20\n",
            "line 21\nline 22\nline 23\nline 24\nline 25\nline 26\nline 27\nline 28\nline 29\nline 30\n",
            "line 31\nline 32\nline 33\nline 34\nline 35\nline 36\nline 37\nline 38\nline 39\nline 40\n",
            "line 41\nline 42\nline 43\nline 44\nline 45\nline 46\nline 47\nline 48\nline 49\nline 50\n",
            "line 51\nline 52\nline 53\nline 54\nline 55\nline 56\nline 57\nline 58\nline 59\nline 60"
        )]);
    } else if case == 13 {
        assert_eq!(report.findings, vec!["unknown test py:t"]);
    } else if case == 14 {
        report.complete_ending(Some(false));
        assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), ["unknown test py:t\nthe bound passed. cut"]);
    }
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_prepare_error($case); })+
    };
}

cases! {
    bounded_with_fault: 0,
    bounded_without_fault: 1,
    fatal: 2,
    learned: 3,
    partial: 4,
    told_while_running: 5,
    told_before_starting: 6,
    bound_before_start_with_fault: 7,
    unfinished_with_fault: 8,
    unfinished_without_fault: 9,
    fatal_with_fault: 10,
    unknown_finding_has_header_then_output: 11,
    unknown_finding_bounds_output: 12,
    unknown_finding_has_header_when_output_empty: 13,
    unknown_finding_keeps_ending_phrase_in_output: 14,
    left_out_returns_failed_path: 15,
}
