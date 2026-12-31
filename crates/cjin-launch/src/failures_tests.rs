// codechi:test zut
use super::failures;
use crate::failure::Failure;
use cjin_cases::ToolFault;
use std::time::Instant;

#[test]
fn failures_carry_the_fatal_the_refusal_at_the_shut_moment_and_the_build_with_no_moment() {
    let shut = Instant::now();
    let fatal = Failure { line: "4:x".into(), at: Some(shut), fault: Some(ToolFault::internal()) };
    let refused = "store opened read-only, write refused: save_runs".to_string();
    let scoped = Failure { line: "4:y".into(), at: Some(shut), fault: None };
    assert_eq!(failures(vec![fatal.clone(), scoped.clone()], Some(refused.clone()), Some(shut), Some("1:b".into())), vec![
        fatal,
        scoped,
        Failure { line: refused, at: Some(shut), fault: Some(ToolFault::new("internal", "the tests run by their own tool, without Jin")) },
        Failure { line: "1:b".into(), at: None, fault: None },
    ]);
    assert_eq!(failures(vec![], None, None, None), vec![]);
}
