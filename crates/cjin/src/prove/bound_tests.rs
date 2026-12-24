// codechi:test zut
use super::{bound::Bound, ProveArgs};
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};
use std::time::{Duration, Instant};

const STOPPED: fn() -> bool = || true;
const RUNNING: fn() -> bool = || false;

#[test]
fn fits_and_ready() {
    for within in [None, Some(Duration::from_secs(3600))] {
        for (signal, expected) in [(STOPPED, false), (RUNNING, true)] {
            let bound = Bound::new(within, Instant::now()).with_stop(signal);
            assert_eq!(bound.fits(Duration::ZERO), expected, "fits {within:?} {expected}");
            assert_eq!(bound.ready(Duration::ZERO), expected, "ready {within:?} {expected}");
        }
    }
}

#[test]
fn r72_the_first_launch_is_made_whatever_it_needs_and_a_later_one_is_held() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "20s"].map(String::from)).unwrap();
    let bound = Bound::new(args.within, Instant::now()).with_stop(RUNNING);
    let need = Duration::from_secs(23);
    assert!(bound.ready(need));
    assert!(!bound.fits(need));
    assert!(!bound.ready(need));

    let mut report = Report { exit: 5, remaining: 1, ..Report::default() };
    bound.close(&args, 1, 1, 0, true, &mut report);
    assert_eq!(report.exit, 4);
    let refusal = report.refusal.unwrap();
    assert!(refusal.contains("1 test runs were started, but the bound stopped 1 tests"), "{refusal}");
    assert!(!refusal.contains("Nothing was launched"), "{refusal}");
    assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "{refusal}");
}

#[test]
fn close() {
    let args = ProveArgs::parse(&["--level", "zut", "--within", "1s"].map(String::from)).unwrap();
    for (signal, launched, ended, saved, listings, initial, stop_text, total_unknown, expected, stop_token) in [
        (STOPPED, 0, 0, false, 0, 0, false, false, 5, Some("ended 0 runs")),
        (STOPPED, 1, 1, false, 0, 5, false, false, 5, Some("ended 1 run")),
        (RUNNING, 0, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 1, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 2, 0, false, 0, 5, false, false, 4, None),
        (RUNNING, 1, 0, true, 0, 5, false, false, 5, None),
        (RUNNING, 0, 0, false, 1, 5, false, false, 5, None),
        (RUNNING, 1, 1, false, 1, 5, false, false, 5, None),
        (RUNNING, 1, 0, false, 1, 5, false, false, 5, None),
        (RUNNING, 0, 0, false, 0, 5, true, false, 5, Some("ended 0 runs")),
        (STOPPED, 0, 0, false, 0, 5, false, true, 5, Some("ended 0 runs")),
    ] {
        let bound = Bound::new(args.within, Instant::now() - Duration::from_secs(2));
        assert!(!bound.fits(Duration::ZERO));
        let mut report = Report { exit: initial, remaining: usize::from(!total_unknown), total_unknown, ..Report::default() };
        if saved {
            report.ran.push(Ran {
                case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
                outcome: "pass".into(), seconds: 0.0, why_error: String::new(), result_id: String::new(),
                output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
            });
        }
        if stop_text {
            report.findings.push(cjin_runner::told_to_stop("git rev-parse"));
        }
        bound.with_stop(signal).close(&args, launched, ended, listings, true, &mut report);
        assert_eq!(report.exit, expected, "{stop_token:?}");
        if expected == 4 {
            let refusal = report.refusal.as_deref().unwrap_or_default();
            assert!(refusal.ends_with("tool fault: no-progress; slower path: a longer --within, or none"), "launched={launched}: {refusal}");
            if launched > 0 {
                let runs = if launched == 1 && ended == 0 { "run was" } else { "runs were" };
                assert!(refusal.contains(&format!("{launched} test {runs} started")), "{refusal}");
                assert!(!refusal.contains("Nothing was launched"), "{refusal}");
            }
            assert!(!refusal.starts_with("4:"));
            assert!(report.findings.is_empty());
        }
        let lines = report.findings.join("\n");
        if let Some(token) = stop_token {
            assert!(lines.contains(token), "{lines}");
        }
        if total_unknown {
            assert!(lines.contains("how many tests are left to run is not yet known; repeat: cjin prove --level zut --within 1s"), "{lines}");
            assert!(!lines.contains("0 tests"), "{lines}");
        }
        assert_eq!(lines.contains("repeat: cjin prove --level zut --within 1s"), expected == 5, "{lines}");
    }
    for (kept, ending) in [(true, "what finished is saved."), (false, "what finished is not kept.")] {
        let mut report = Report::default();
        Bound::new(None, Instant::now()).with_stop(STOPPED).close(&args, 2, 1, 0, kept, &mut report);
        assert!(report.findings.iter().any(|line| line.ends_with(ending)), "{:?}", report.findings);
    }
}
