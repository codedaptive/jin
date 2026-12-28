// codechi:test zut
use cjin_rows::Row;
use cjin_runner::Runner;

const REFUSAL: &str = "store opened read-only, write refused: save_build_reads";

macro_rules! faults_left_rows {
    ($($name:ident: $reply:expr, $ended:expr, $named:expr, $shut:expr, $reason:expr;)+) => {$ (
        #[test]
        fn $name() { faults_left_row($reply, $ended, $named, $shut, $reason); }
    )+};
}

faults_left_rows! {
    store_failure_named_once: Err("read failed".into()), false, Some("store unusable for this call: read failed"), true, Some("store-not-ready");
    failure_taken_by_a_run_not_repeated: Err("read failed".into()), true, None, true, None;
    refusal_named_once: Err(REFUSAL.into()), false, Some("a write reached a store Jin opened read-only and the store refused it (save_build_reads)."), true, Some("internal");
    refusal_taken_by_a_run_not_repeated: Err(REFUSAL.into()), true, None, true, None;
    no_store_failure: Ok(None), false, None, false, None;
}

fn faults_left_row(reply: Result<Option<Vec<Row>>, String>, ended: bool, named: Option<&str>, shut: bool, reason: Option<&str>) {
    crate::call_store::fixture::with_reads(reply, |runner| {
        assert_eq!(runner.store.build_reads(runner.reads.unwrap(), "unit", "artifact"), None);
        if ended {
            assert!(runner.store.ended(vec![]).is_err());
        }
        let faults = runner.faults_left();
        assert_eq!(faults.iter().map(|fault| fault.cause.as_str()).collect::<Vec<_>>(), named.into_iter().collect::<Vec<_>>());
        assert_eq!(faults.iter().map(|fault| fault.fault.reason.as_str()).collect::<Vec<_>>(), reason.into_iter().collect::<Vec<_>>());
        assert_eq!(runner.ctx.permit.shut_at().is_some(), shut);
        assert!(runner.faults_left().is_empty());
    });
}
