// codechi:test zut
use super::finish_faults;
use cjin_cases::ToolFault;
use cjin_report::{Report, StopKind};
use cjin_runner::{MetFault, RunFault};
use std::time::{Duration, Instant};

#[test]
fn scratch_faults_left_are_carried_once_or_ranked_against_the_stop() {
    let base = Instant::now();
    let stop_at = base + Duration::from_secs(1);
    let after = base + Duration::from_secs(2);
    let (past_met, past_stop) = base.checked_sub(Duration::from_secs(2))
        .map(|met| (met, met + Duration::from_secs(1)))
        .unwrap_or_else(|| (base.checked_sub(Duration::from_nanos(1)).unwrap(), base));
    for (name, met, stop, told_exit, carried, late) in [
        ("no stop", base, None, None, true, false),
        ("before told", base, Some(stop_at), Some(4), false, false),
        ("at told", stop_at, Some(stop_at), Some(5), false, true),
        ("before unnamed stop", base, Some(stop_at), None, true, false),
        ("before an already elapsed stop", past_met, Some(past_stop), None, true, false),
        ("after unnamed stop", after, Some(stop_at), None, false, true),
    ] {
        let mut report = Report::default();
        if told_exit.is_some() {
            report.stop_kind.insert(StopKind::Told);
            report.told = true;
        }
        let fault = ToolFault::new("no-temp-folder", "retry");
        let faults = ["/tmp/x: denied", "/tmp/y: denied"].map(|cause| MetFault { fault: fault.clone(), cause: cause.into(), met });
        let result = finish_faults(&mut report, Ok(()), faults.into_iter(), stop, false, false);
        if carried {
            assert_eq!(result, Err(RunFault::Failed("4:/tmp/x: denied\ntool fault: no-temp-folder; slower path: retry".into())), "{name}");
            let Err(RunFault::Failed(text)) = result else { unreachable!() };
            assert_eq!(ToolFault::from_text(&text), Some(fault), "{name}");
            assert_eq!(ToolFault::cause(&text).as_deref(), Some("/tmp/x: denied"), "{name}");
            assert!(report.faults.is_empty() && report.late_faults.is_empty() && report.findings.is_empty(), "{name}");
        } else {
            assert_eq!(result, Ok(()), "{name}");
            if let Some(expected_exit) = told_exit {
                assert_eq!(report.exit, expected_exit, "{name}");
            }
            assert_eq!(report.findings, ["/tmp/x: denied"], "{name}");
            assert_eq!(report.faults, [fault], "{name}");
            assert_eq!(report.late_faults.first().map(|mark| mark.met), late.then_some(met), "{name}");
        }
    }
}

#[test]
fn a_stop_ending_exits_one_over_a_tool_fault_and_unknown_work() {
    let fault = "4:a is missing\ntool fault: tool-missing; slower path: install it";
    for (name, result, stop, met, expected) in [
        ("build stop", Err(RunFault::Failed("1:a does not compile".into())), None, false, 1),
        ("tool fault", Err(RunFault::Failed(fault.into())), None, true, 4),
        ("listing stop before a tool fault", Err(RunFault::Failed(fault.into())), Some(StopKind::Listing), true, 1),
        ("no error", Ok(()), None, false, 5),
    ] {
        let mut report = Report { total_unknown: true, ..Report::default() };
        report.stop_kind.extend(stop);
        if met {
            report.add_fault(ToolFault::from_text(fault).unwrap());
        }
        let ended = finish_faults(&mut report, result.clone(), std::iter::empty(), None, false, false);
        assert_eq!(ended, result, "{name}");
        assert_eq!(report.exit, expected, "{name}");
    }
}

fn check_met_order(case: u8) {
    let early = Instant::now();
    let late = early + Duration::from_secs(1);
    let (faults, expected_result, expected_findings) = match case {
        0 => (
            vec![MetFault::new("cargo", "build", "late", "tool-failed", late),
                 MetFault::new("pytest", "test", "early", "wait-error", early)],
            Ok(()),
            vec!["pytest: test: early", "cargo: build: late"],
        ),
        1 => (
            vec![
                MetFault { fault: ToolFault::new("no-temp-folder", "retry"), cause: "/tmp/late: denied".into(), met: late },
                MetFault { fault: ToolFault::new("no-temp-folder", "retry"), cause: "/tmp/early: denied".into(), met: early },
            ],
            Err(RunFault::Failed("4:/tmp/early: denied\ntool fault: no-temp-folder; slower path: retry".into())),
            vec![],
        ),
        _ => unreachable!(),
    };
    let mut report = Report::default();
    let result = finish_faults(&mut report, Ok(()), faults.into_iter(), None, false, false);
    assert_eq!(result, expected_result);
    assert_eq!(report.findings, expected_findings);
}

macro_rules! met_order_rows {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_met_order($case); })+
    };
}

met_order_rows! {
    runners_later_met_first: 0,
    carry_earliest_no_temp_folder: 1,
}
