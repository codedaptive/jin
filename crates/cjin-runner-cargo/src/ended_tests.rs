// codechi:test zut
use super::super::CallStore;
use cjin_runner::{Ending, Permit, TestRun};

macro_rules! ended_rows {
    ($($name:ident: $refused:expr, $failed:expr, $fatal:expr;)+) => {$ (
        #[test]
        fn $name() { ended_row($refused, $failed, $fatal); }
    )+};
}

ended_rows! {
    no_failure: false, false, None;
    refusal: true, false, Some("4:a write reached a store Jin opened read-only and the store refused it (save_build_reads).\ntool fault: internal; slower path: the tests run by their own tool, without Jin");
    failure: false, true, Some("4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
    failure_and_refusal: true, true, Some("4:store unusable for this call: read failed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first");
}

fn ended_row(refused: bool, failed: bool, fatal: Option<&str>) {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    if refused {
        call.missing::<()>(Err("store opened read-only, write refused: save_build_reads".into()));
    }
    if failed {
        call.missing::<()>(Err("read failed".into()));
    }
    let clock = std::time::Instant::now();
    let runs = vec![TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None,
        fault: None, why: String::new(), output: "finished".into(), duration_ms: Some(0), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    }];
    match fatal {
        None => assert_eq!(call.ended(runs.clone()).unwrap(), runs),
        Some(line) => {
            let error = call.ended(runs.clone()).unwrap_err();
            assert!(matches!(&error.ending, Ending::Fatal(_)));
            assert_eq!(error.kept, runs.into_iter().map(Some).collect::<Vec<_>>());
            assert_eq!(error.fatal_line().as_deref(), Some(line));
            assert_eq!(error.faults.len(), 1);
            if failed {
                assert_eq!(error.faults[0].met, call.failed().unwrap().met);
            }
            assert_eq!(call.unnamed_failure(), None);
        }
    }
    assert_eq!(permit.shut_at().is_some(), fatal.is_some());
}
