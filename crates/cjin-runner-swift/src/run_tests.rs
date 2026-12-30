// codechi:test zut
use crate::{result::result, End, TestRun};

#[test]
fn skips_have_no_error_in_complete_or_stopped_runs() {
    let base = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
        reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
        duration_ms: Some(0), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    };
    for (outcome, why) in [("skipped", ""), ("error", "diagnostic")] {
        let end = End { outcome: outcome.into(), why: "diagnostic".into(), ..End::default() };
        let run = result(&end, &base);
        assert_eq!((run.outcome.as_str(), run.why.as_str()), (outcome, why));
    }
}

macro_rules! exited_own_time_rows {
    ($($name:ident: $count:expr, $wall:expr, $kept:expr, $nonzero:expr, $expected:expr;)+) => {$ (
        #[test]
        fn $name() { exited_own_time_row($count, $wall, $kept, $nonzero, $expected); }
    )+};
}

exited_own_time_rows! {
    exited_grouped_own_time_with_overhead: 2, Some(61_000), false, false, &[(Some(250), Some(31_250)), (Some(29_500), Some(31_250))];
    exited_grouped_own_time_beyond_wall: 2, Some(2_000), false, false, &[(Some(250), Some(0)), (Some(29_500), Some(0))];
    exited_grouped_own_time_without_wall: 2, None, false, false, &[(Some(250), None), (Some(29_500), None)];
    exited_single_own_time_with_overhead: 1, Some(61_000), false, false, &[(Some(250), Some(60_750))];
    exited_single_own_time_without_wall: 1, None, false, false, &[(Some(250), None)];
    exited_kept_failure_own_time_with_wall: 2, Some(61_000), true, false, &[(Some(250), Some(60_750))];
    exited_kept_failure_own_time_without_wall: 2, None, true, false, &[(Some(250), None)];
    exited_nonzero_with_reported_pass: 1, Some(61_000), false, true, &[(Some(250), Some(60_750))];
}

fn exited_own_time_row(count: usize, wall: Option<i64>, kept: bool, nonzero: bool, expected: &[(Option<i64>, Option<i64>)]) {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;

    let cases = ["one", "two"].map(|node| cjin_cases::TestCase {
        id: format!("swift:test.swift::{node}"), runner: "swift".into(),
        kind: cjin_cases::TestKind::Swift { node: format!("test.swift::{node}") },
    });
    let ids: Vec<String> = ["one", "two"].into_iter().take(count).map(str::to_string).collect();
    let ended = ids.iter().enumerate().take(if kept { 1 } else { count }).map(|(i, id)| {
        (id.clone(), End {
            reported: true, outcome: if kept { "fail" } else { "pass" }.into(),
            seconds: [0.25, 29.5][i], ..End::default()
        })
    }).collect();
    let base = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
        reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
        duration_ms: wall, file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let raw = if nonzero { if cfg!(unix) { 256 } else { 1 } } else { 0 };
    let result = crate::exited::exited(
        &cases.each_ref()[..count], &ids, &ended, base, String::new(), std::process::ExitStatus::from_raw(raw), |_| Ok(true),
    );
    let runs = if kept {
        let Err(cjin_runner::RunError { ending: cjin_runner::Ending::Partial, kept, .. }) = result else { panic!("{result:?}") };
        kept.into_iter().flatten().collect::<Vec<_>>()
    } else {
        result.unwrap()
    };
    assert_eq!(runs.iter().map(|r| (r.duration_ms, r.file_duration_ms)).collect::<Vec<_>>(), expected);
    if nonzero {
        assert_eq!(runs[0].reason, Some(cjin_rows::Reason::Unclear));
    } else {
        let outcome = if kept { "fail" } else { "pass" };
        assert!(runs.iter().all(|r| r.outcome == outcome), "{runs:?}");
    }
}

#[test]
fn exited_partial_subtracts_discarded_pass_time() {
    #[cfg(unix)]
    use std::os::unix::process::ExitStatusExt;
    #[cfg(windows)]
    use std::os::windows::process::ExitStatusExt;

    let cases = ["one", "two", "three"].map(|node| cjin_cases::TestCase {
        id: format!("swift:test.swift::{node}"), runner: "swift".into(),
        kind: cjin_cases::TestKind::Swift { node: format!("test.swift::{node}") },
    });
    let ids = ["one", "two", "three"].map(str::to_string);
    let ended = [("one", "pass", 0.25), ("two", "fail", 29.5)].into_iter()
        .map(|(id, outcome, seconds)| (id.to_string(), End {
            reported: true, outcome: outcome.into(), seconds, ..End::default()
        })).collect();
    let base = TestRun {
        build_records: Default::default(),
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
        reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(), output: String::new(),
        duration_ms: Some(61_000), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let status = std::process::ExitStatus::from_raw(if cfg!(unix) { 256 } else { 1 });
    let result = crate::exited::exited(&cases.each_ref(), &ids, &ended, base, String::new(), status, |_| Ok(true));
    let Err(cjin_runner::RunError { ending: cjin_runner::Ending::Partial, kept, .. }) = result else { panic!("{result:?}") };
    assert_eq!(kept.iter().map(|r| r.as_ref().map(|r| (r.outcome.as_str(), r.duration_ms, r.file_duration_ms))).collect::<Vec<_>>(),
        [None, Some(("fail", Some(29_500), Some(31_250))), None]);
}

macro_rules! limited_own_time_rows {
    ($($name:ident: $end:expr, $expected:expr, $file:expr;)+) => {$ (
        #[test]
        fn $name() {
            let base = TestRun {
                build_records: Default::default(),
                started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
                ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
                reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(),
                output: String::new(), duration_ms: Some(61_000), file_duration_ms: None, rows: vec![],
                group: None, untracked: vec![], fault: None,
            };
            let end: Option<End> = $end;
            let run = super::limited(base, String::new(), end.as_ref());
            assert_eq!(run.reason, Some(cjin_rows::Reason::Limit));
            assert_eq!((run.duration_ms, run.file_duration_ms), ($expected, $file));
        }
    )+};
}

limited_own_time_rows! {
    limited_without_own_time: None, None, Some(61_000);
    limited_with_own_time: Some(End { reported: true, seconds: 0.25, ..End::default() }), Some(250), Some(60_750);
    limited_own_time_beyond_wall: Some(End { reported: true, seconds: 62.0, ..End::default() }), Some(62_000), Some(0);
}

macro_rules! finished_own_time_rows {
    ($($name:ident: $wall:expr, $ends:expr, $expected:expr;)+) => {$ (
        #[test]
        fn $name() {
            let ids = ["one".to_string(), "two".to_string()];
            let ended = $ends.into_iter().map(|(id, seconds, reported)| {
                (id.to_string(), End { seconds, reported, outcome: "pass".into(), ..End::default() })
            }).collect();
            let base = TestRun {
                build_records: Default::default(),
                started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
                ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(),
                reason: None, leftovers: vec![], input_gap: 0, outcome: "error".into(), why: String::new(),
                output: String::new(), duration_ms: $wall, file_duration_ms: None, rows: vec![],
                group: None, untracked: vec![], fault: None,
            };
            let runs = super::finished(&ids, &ended, &base);
            assert_eq!(runs.iter().map(|run| run.as_ref().map(|r| (r.duration_ms, r.file_duration_ms))).collect::<Vec<_>>(), $expected);
        }
    )+};
}

finished_own_time_rows! {
    finished_partial_with_wall: Some(61_000), [("one", 0.25, true)], vec![Some((Some(250), Some(60_750))), None];
    finished_unreported_end_is_measured: Some(61_000), [("one", 0.25, false), ("two", 29.5, true)], vec![Some((Some(250), Some(31_250))), Some((Some(29_500), Some(31_250)))];
    finished_beyond_wall: Some(1_000), [("one", 0.25, true), ("two", 29.5, true)], vec![Some((Some(250), Some(0))), Some((Some(29_500), Some(0)))];
}
