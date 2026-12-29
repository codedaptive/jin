// codechi:test zut
use super::super::CallStore;
use cjin_runner::Permit;
use cjin_store::Unusable;

macro_rules! missing_rows {
    ($($name:ident: $input:expr, $value:expr, $refusal:expr, $cause:expr;)+) => {$ (
        #[test]
        fn $name() { missing_row($input, $value, $refusal, $cause); }
    )+};
}

missing_rows! {
    value: Ok(7), Some(7), None, None;
    refusal: Err("store opened read-only, write refused: save_build_reads".into()), None,
        Some("a write reached a store Jin opened read-only and the store refused it (save_build_reads)."), None;
    refusal_save_runs: Err("store opened read-only, write refused: save_runs".into()), None,
        Some("a write reached a store Jin opened read-only and the store refused it (save_runs)."), None;
    unusable: Err(Unusable::new("deadline").to_string()), None, None,
        Some("store unusable for this call: deadline");
    plain: Err("read failed".into()), None, None, Some("store unusable for this call: read failed");
}

fn missing_row(input: Result<i32, String>, value: Option<i32>, refusal: Option<&str>, cause: Option<&str>) {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    assert_eq!(call.missing(input), value);
    assert_eq!(call.refused.get().map(|met| met.cause.as_str()), refusal);
    assert_eq!(call.refused.get().map(|met| met.fault.clone()), refusal.map(|_| cjin_cases::ToolFault::internal()));
    let failed = call.failed();
    assert_eq!(permit.shut_at(), failed.as_ref().or(call.refused.get()).map(|met| met.met));
    assert_eq!(failed.as_ref().map(|f| f.cause.as_str()), cause);
    assert_eq!(failed.as_ref().map(|f| f.fault.reason.as_str()), cause.map(|_| "store-not-ready"));
    if let Some(first) = failed {
        let shut = permit.shut_at();
        assert_eq!(call.missing::<i32>(Err("another failure".into())), None);
        assert_eq!(call.failed(), Some(first));
        assert_eq!(permit.shut_at(), shut);
    }
}

#[test]
fn refusal_latches_once_and_shuts_the_permit() {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    assert_eq!(call.missing::<i32>(Err("store opened read-only, write refused: save_build_reads".into())), None);
    assert_eq!(call.refused.get().map(|met| met.cause.as_str()),
        Some("a write reached a store Jin opened read-only and the store refused it (save_build_reads)."));
    assert_eq!(call.refused.get().map(|met| met.fault.clone()), Some(cjin_cases::ToolFault::internal()));
    let shut = permit.shut_at();
    assert!(shut.is_some());
    assert_eq!(call.missing::<i32>(Err("store opened read-only, write refused: save_runs".into())), None);
    assert_eq!(call.refused.get().map(|met| met.cause.as_str()),
        Some("a write reached a store Jin opened read-only and the store refused it (save_build_reads)."));
    assert_eq!(permit.shut_at(), shut);
    assert_eq!(call.failed(), None);
}
