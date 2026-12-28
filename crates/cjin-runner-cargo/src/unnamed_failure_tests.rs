// codechi:test zut
use super::super::CallStore;

const REFUSAL: &str = "store opened read-only, write refused: save_build_reads";

macro_rules! unnamed_failure_rows {
    ($($name:ident: $input:expr, $ended:expr, $expected:expr, $reason:expr;)+) => {$ (
        #[test]
        fn $name() { unnamed_failure_row($input, $ended, $expected, $reason); }
    )+};
}

unnamed_failure_rows! {
    no_failure: None, false, None, None;
    failure_once: Some("read failed"), false, Some("store unusable for this call: read failed"), Some("store-not-ready");
    after_ended: Some("read failed"), true, None, None;
    refusal_once: Some(REFUSAL), false, Some("a write reached a store Jin opened read-only and the store refused it (save_build_reads)."), Some("internal");
    refusal_after_ended: Some(REFUSAL), true, None, None;
}

fn unnamed_failure_row(input: Option<&str>, ended: bool, expected: Option<&str>, reason: Option<&str>) {
    let permit = cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
    let call = CallStore::new(&permit);
    if let Some(error) = input {
        assert_eq!(call.missing::<()>(Err(error.into())), None);
    }
    if ended {
        assert!(call.ended(vec![]).is_err());
    }
    let first = call.unnamed_failure();
    assert_eq!(first.as_ref().map(|fault| fault.cause.as_str()), expected);
    assert_eq!(first.as_ref().map(|fault| fault.fault.reason.as_str()), reason);
    assert_eq!(call.unnamed_failure(), None);
}
