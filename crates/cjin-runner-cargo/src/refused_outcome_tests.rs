use super::refused_outcome;
use cjin_cases::ToolFault;
use cjin_runner::{Discovery, ListingError, MetFault, StopKind};
use std::time::Instant;

#[test]
fn refused_outcome_judges_each_listing() {
    let refusal = MetFault { fault: ToolFault::new(cjin_cases::STORE_NOT_READY, "x"),
        cause: "read-only store".into(), met: Instant::now() };
    let earlier = MetFault { fault: ToolFault::new("tool-missing", "run manually"),
        cause: "cargo unavailable".into(), met: Instant::now() };
    let pending = |message: &str, stop, tracer_fault, fault, changed: Option<&str>| {
        Err(ListingError::Pending {
            message: message.into(), stop, tracer_fault, tests: vec!["r:sample::test".into()],
            fault, changed: changed.map(str::to_owned),
        })
    };
    let discovery = || Ok(Discovery {
        rows: vec![], tests: vec!["r:sample::test".into()], ignored: vec!["r:sample::ignored".into()], uncollected: vec![],
    });
    let cases = [
        ("no refusal discovery", discovery(), None, "unchanged"),
        ("no refusal pending", pending("5:listing failed", None, false, None, None), None, "unchanged"),
        ("discovery", discovery(), Some(refusal.clone()), "discovery"),
        ("changed", pending("prior message", None, false, None, Some("sample/src/lib.rs")), Some(refusal.clone()), "changed"),
        ("numeric prefix", pending("1:listing failed", None, false, None, None), Some(refusal.clone()), "numeric"),
        ("plain pending", pending("5:listing failed", None, false, None, None), Some(refusal.clone()), "plain"),
        ("bound with fault", pending("bound", Some(StopKind::Bound), false, Some(earlier.clone()), None), Some(refusal.clone()), "kept"),
        ("fatal stop", Err(ListingError::Fatal("1:stopped".into())), Some(refusal.clone()), "kept"),
        ("tracer fault", pending("tracer failed", None, true, None, None), Some(refusal.clone()), "kept"),
        ("existing tool fault", pending("cargo unavailable", None, false, Some(earlier.clone()), None), Some(refusal.clone()), "kept"),
    ];
    let mut failed = Vec::new();
    for (label, result, refused, expected) in cases {
        if std::panic::catch_unwind(|| {
            let original = result.as_ref().err().cloned();
            let (actual, beside) = refused_outcome("sample", result, refused);
            if expected == "unchanged" || expected == "kept" {
                assert_eq!(beside, if expected == "kept" { Some(refusal.clone()) } else { None }, "{label}");
                match (actual, original) {
                    (Err(actual), Some(original)) => assert_eq!(actual, original, "{label}"),
                    (Ok(actual), None) => {
                        assert!(actual.rows.is_empty(), "{label}");
                        assert_eq!(actual.tests, ["r:sample::test"], "{label}");
                        assert_eq!(actual.ignored, ["r:sample::ignored"], "{label}");
                        assert!(actual.uncollected.is_empty(), "{label}");
                    }
                    _ => panic!("{label}: result changed"),
                }
                return;
            }
            assert_eq!(beside, None, "{label}");
            let Err(ListingError::Pending { message, tracer_fault, tests, stop, fault, changed }) = actual
                else { panic!("{label}: expected pending refusal") };
            assert_eq!(fault, Some(refusal.clone()), "{label}");
            assert_eq!(stop, None, "{label}");
            assert!(!tracer_fault, "{label}");
            assert_eq!(tests, ["r:sample::test"], "{label}");
            match expected {
                "discovery" => { assert_eq!(message, "read-only store"); assert_eq!(changed, None); }
                "changed" => {
                    assert_eq!(changed.as_deref(), Some("sample/src/lib.rs"));
                    assert!(message.starts_with("sample/src/lib.rs changed while Listing sample ran. Prove again when nothing is editing the tree.\n"), "{message}");
                    assert!(message.contains("read-only store"), "{message}");
                }
                "numeric" => {
                    assert_eq!(changed, None);
                    assert_eq!(message, "1:listing failed\nread-only store");
                }
                "plain" => {
                    assert_eq!(changed, None);
                    assert!(message.contains("5:listing failed"), "{message}");
                    assert!(message.contains("read-only store"), "{message}");
                }
                _ => unreachable!(),
            }
        }).is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
