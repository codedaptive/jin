// codechi:test zut
use super::{CallKind, StoreCall};
use cjin_store::Deadline;
use std::time::{Duration, Instant};

fn out_of_time(case: &str, expected: bool) {
    let call = StoreCall::saying(CallKind::TestsFor, |_| {}).with_deadline(Duration::ZERO);
    let deadline = Deadline::new(Duration::ZERO).check("tests_for_paths", Instant::now()).unwrap_err().to_string();
    match case {
        "fresh" => {}
        "deadline" => call.missing(&deadline),
        "locked" => call.missing("4:locked"),
        "locked_first" => { call.missing("4:locked"); call.missing(&deadline); }
        "deadline_first" => { call.missing(&deadline); call.missing("4:locked"); }
        _ => unreachable!(),
    }
    assert_eq!(call.out_of_time(), expected, "{case}");
}

macro_rules! cases {
    ($($name:ident: ($case:literal, $expected:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { out_of_time($case, $expected); }
    )+};
}

cases! {
    fresh: ("fresh", false),
    deadline: ("deadline", true),
    locked_with_expired_budget: ("locked", false),
    locked_first: ("locked_first", false),
    deadline_first: ("deadline_first", true),
}
