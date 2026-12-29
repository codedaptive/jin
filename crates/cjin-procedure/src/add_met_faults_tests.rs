// codechi:test zut
use crate::add_met_faults::add_met_faults;
use cjin_cases::ToolFault;
use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

fn check_add_met_faults(case: u8) {
    let t0 = Instant::now();
    let t1 = t0 + Duration::from_secs(1);
    let t2 = t0 + Duration::from_secs(2);
    if case >= 5 {
        let (cause, launched, expected, store, receipt_written) = match case {
            5 => ("store unusable for this call: disk I/O error", false, "store not ready, nothing run: disk I/O error", true, None),
            6 | 9 | 11 => ("store unusable for this call: disk I/O error", true, "store not ready, nothing run: disk I/O error", true, None),
            10 | 13 => ("store unusable for this call: disk I/O error", true, "store not ready, results not kept: disk I/O error", true, Some(false)),
            8 => ("cargo: build: wait failed", true, "cargo: build: wait failed", false, None),
            12 => ("store unusable for this call: disk I/O error", false, "store not ready, results not kept: disk I/O error", true, Some(false)),
            _ => unreachable!(),
        };
        let fault = if store {
            MetFault { met: t0, cause: cause.into(), fault: ToolFault::store_not_ready() }
        } else {
            MetFault::new("cargo", "build", "wait failed", "wait-error", t0)
        };
        let mut report = Report::default();
        let run = match case {
            9 => Some(("", vec![cjin_rows::Row::new(cjin_rows::WT, "untracked.txt", "hash")])),
            10 => Some(("r1", vec![cjin_rows::Row::isolation("t", &Default::default(), false)])),
            13 => Some(("r1", vec![])),
            _ => None,
        };
        if let Some((result_id, reads)) = run {
            let test = cjin_cases::TestCase {
                id: "py:t".into(), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: "t".into() },
            };
            report.ran.push(cjin_report::Ran {
                case: test, outcome: "pass".into(), seconds: 0.5, why_error: String::new(), reason: None,
                result_id: result_id.into(), output: String::new(), rows: vec![], reads,
                compiled: Default::default(), why: vec![], duration_ms: 500,
            });
            if case == 9 {
                report.not_kept.insert("py:t".into(), cjin_report::NotKept {
                    reason: cjin_report::NotKeptReason::Untracked, path: "untracked.txt".into(),
                });
            }
        }
        if case == 11 {
            report.pending.push((cjin_cases::TestCase {
                id: "py:t".into(), runner: "py".into(), kind: cjin_cases::TestKind::Pytest { node: "t".into() },
            }, vec!["learn".into()]));
        }
        if case == 12 {
            report.receipt_to_write = true;
        }
        add_met_faults(&mut report, vec![fault], None, launched);
        assert_eq!(report.receipt_written, receipt_written);
        assert_eq!(report.findings, vec![expected]);
        return;
    }
    let (met, stopped, has_fault, is_late) = match case {
        0 => (t0, Some(t1), true, false),
        1 => (t2, Some(t1), true, true),
        2 => (t1, Some(t1), true, true),
        3 => (t2, None, true, false),
        4 => (t0, Some(t1), false, false),
        _ => unreachable!(),
    };
    let fault = MetFault::new("cargo", "build", "wait failed", "wait-error", met);
    let input = if has_fault { vec![fault.clone()] } else { vec![] };
    let expected_faults = if has_fault { vec![fault.fault.clone()] } else { vec![] };
    let expected_late = if is_late {
        vec![LateFault { fault: fault.fault, met }]
    } else {
        vec![]
    };
    let mut report = Report::default();
    add_met_faults(&mut report, input, stopped, false);
    assert_eq!(report.faults, expected_faults);
    assert_eq!(report.late_faults, expected_late);
    assert_eq!(report.findings, if has_fault { vec!["cargo: build: wait failed"] } else { vec![] });
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_add_met_faults($case); })+
    };
}

cases! {
    before_stop: 0,
    after_stop: 1,
    at_stop: 2,
    no_stop: 3,
    no_faults: 4,
    store_unusable_before_launch: 5,
    store_unusable_after_launch_without_finished_work: 6,
    non_store_fault_after_launch: 8,
    store_unusable_after_untracked_run: 9,
    store_unusable_after_saveable_run: 10,
    store_unusable_with_only_learn_pending: 11,
    store_unusable_with_receipt_and_no_launch: 12,
    store_unusable_with_result_id_and_empty_reads: 13,
}

fn check_met_order(added: [(&str, &str, &str, u64); 2], kept: &[usize], findings: [&str; 2]) {
    let t0 = Instant::now();
    let faults: Vec<_> = added.iter()
        .map(|(command, cause, reason, seconds)| MetFault::new("cargo", command, cause, reason, t0 + Duration::from_secs(*seconds)))
        .collect();
    let expected: Vec<_> = kept.iter().map(|index| faults[*index].fault.clone()).collect();
    let mut report = Report::default();
    add_met_faults(&mut report, faults, Some(t0 + Duration::from_secs(2)), false);
    assert_eq!(report.faults, expected);
    assert_eq!(report.findings, findings);
}

macro_rules! met_order_rows {
    ($($name:ident: ($added:expr, $reasons:expr, $findings:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check_met_order($added, $reasons, $findings); })+
    };
}

met_order_rows! {
    later_met_first: (
        [("build", "late", "tool-failed", 1), ("test", "early", "wait-error", 0)],
        &[1, 0],
        ["cargo: test: early", "cargo: build: late"]),
    no_temp_first_at_same_moment: (
        [("build", "failed", "tool-failed", 0), ("test", "no scratch", "no-temp-folder", 0)],
        &[1, 0],
        ["cargo: test: no scratch", "cargo: build: failed"]),
    one_per_reason_at_the_earliest: (
        [("test", "late", "tool-failed", 1), ("build", "early", "tool-failed", 0)],
        &[1],
        ["cargo: build: early", "cargo: test: late"]),
}
