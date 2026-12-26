// codechi:test zut
use crate::Ran;
use cjin_cases::{TestCase, TestKind};

pub(crate) fn row(outcome: &str) -> Ran {
    Ran {
        case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
        outcome: outcome.into(), seconds: 0.125, why_error: String::new(), reason: None, result_id: String::new(),
        output: String::new(), rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 125,
    }
}

#[test]
fn reason_and_padding() {
    let mut ran = row("fail");
    assert_eq!(ran.line(), "ran fail  0.12s py:t");
    ran.why_error = "missing input".into();
    assert_eq!(ran.line(), "ran fail  0.12s py:t");
    ran.reason = Some(cjin_rows::Reason::Exit(3));
    assert_eq!(ran.line(), "ran fail  0.12s py:t (exit 3)");
}
