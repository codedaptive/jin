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
        let result = finish_faults(&mut report, Ok(()), faults.into_iter(), stop, false);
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
