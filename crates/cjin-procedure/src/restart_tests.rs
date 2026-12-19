// codechi:test zut
use crate::restart::keep_met;
use cjin_cases::{TestCase, TestKind, ToolFault};
use cjin_report::Report;
use std::path::Path;

#[test]
fn keeps_standing_items_once_and_recounts_the_wide_inventory() {
    let case = |id: &str| TestCase {
        id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() },
    };
    let levels = ["zut".into()];
    for drawn in [
        "Ting: incomplete".into(),
        "py:a: Ting could not place it in a file".into(),
        "a around its interface; the zone's receipt is not trusted for it.".into(),
        "a.py has tests inside product code; they run as zut".into(),
        "py:a: reached only through uncertain edges; run it".into(),
        crate::declaration::declaration(Path::new("\0"), "a.py", &levels),
        crate::unknown_level::unknown_level("a.py", "other", &levels),
        crate::unzoned_level::unzoned_level("a.py", "zut", None),
    ] {
        let met = Report {
            faults: vec![ToolFault::new("no-runner", "run a directly")],
            refusal: Some("shared\na refused".into()),
            findings: vec![drawn, "shared".into(), "listing failed".into(),
                "1 ignored test not run; --include-ignored to run them".into()],
            pending: vec![(case("a"), vec!["blocked".into()]), (case("b"), vec![])],
            held: 9,
            total_unknown: true,
            ..Report::default()
        };
        let mut wide = Report {
            wide: Some("not ready".into()),
            refusal: Some("b refused\nshared".into()),
            findings: vec!["shared".into(), "3 ignored tests not run; --include-ignored to run them".into()],
            pending: vec![(case("b"), vec!["wide".into()])],
            held: 1,
            ..Report::default()
        };
        keep_met(met, &mut wide);
        assert_eq!(wide.faults, [ToolFault::new("no-runner", "run a directly")]);
        assert_eq!(wide.exit, 4);
        assert_eq!(wide.refusal.as_deref(), Some("b refused\nshared\na refused"));
        assert_eq!(wide.findings, ["shared", "3 ignored tests not run; --include-ignored to run them", "listing failed"]);
        assert_eq!((wide.remaining, wide.inventory), (2, 3));
        assert_eq!(wide.pending[0].0.id, "b");
        assert_eq!(wide.pending[0].1, ["wide"]);
        assert_eq!(wide.pending[1].0.id, "a");
        assert_eq!(wide.pending[1].1, ["blocked"]);
        assert!(wide.total_unknown);
    }
}

#[test]
fn wide_results_clear_picked_pending() {
    let case = |id: &str| TestCase {
        id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node: id.into() },
    };
    let picked = Report {
        pending: vec![(case("ran"), vec![]), (case("answered"), vec![])],
        ..Report::default()
    };
    let mut wide = Report {
        ran: vec![cjin_report::Ran {
            case: case("ran"), outcome: "pass".into(), why_error: String::new(), seconds: 0.0,
            result_id: "new".into(), output: String::new(), rows: vec![], reads: vec![],
            compiled: Default::default(), why: vec![], duration_ms: 0,
        }],
        answered: vec![(case("answered"), cjin_report::Answer {
            outcome: "pass".into(), result_id: "stored".into(), message: String::new(),
        })],
        ..Report::default()
    };
    keep_met(picked, &mut wide);
    assert!(wide.pending.is_empty());
    assert_eq!((wide.remaining, wide.inventory, wide.exit), (0, 2, 0));
}
