// codechi:test zut
use super::store_failed;
use cjin_cases::{TestCase, TestKind};
use cjin_report::{Ran, Report};

#[test]
fn recovers_store_errors_before_and_after_launch() {
    let mut report = Report::default();
    assert!(store_failed("4:git failed", &report, 2).is_none());
    let error = "4:store not ready, nothing run: busy\ntool fault: store-not-ready; slower path: retry";
    let (proved, cause) = store_failed(error, &report, 2).unwrap();
    assert_eq!((proved.launched, proved.stopped), (0, 0));
    assert_eq!(proved.listings_saved, 2);
    assert_eq!(cause, "store not ready, nothing run: busy");
    for output in ["passed".into(), cjin_runner::told_to_stop("test"),
        "test was stopped at the bound --within gave this invocation".into(),
        "Ting was stopped at the call's --within bound; the same command asks again".into()] {
        report.ran.push(Ran {
            case: TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } },
            outcome: String::new(), seconds: 0.0, why_error: String::new(), result_id: String::new(),
            output, rows: vec![], reads: vec![], compiled: Default::default(), why: vec![], duration_ms: 0,
        });
    }
    let error = "4:Stopped. What finished is not kept.\nstore not ready, results not kept: busy\ntool fault: store-not-ready; slower path: retry";
    let (proved, cause) = store_failed(error, &report, 2).unwrap();
    assert_eq!((proved.launched, proved.stopped), (4, 3));
    assert_eq!(proved.listings_saved, 2);
    assert_eq!(cause, "Stopped. What finished is not kept.\nstore not ready, results not kept: busy");
    for error in [
        "4:git failed\ntool fault: git; slower path: g\nstore not ready, results not kept: busy\ntool fault: store-not-ready; slower path: p",
        "4:store not ready, results not kept: busy\ntool fault: store-not-ready; slower path: p\ngit failed\ntool fault: git; slower path: g",
    ] {
        assert!(store_failed(error, &Report::default(), 0).is_some(), "{error}");
        assert!(crate::save_failed::save_failed(error), "{error}");
    }
}
