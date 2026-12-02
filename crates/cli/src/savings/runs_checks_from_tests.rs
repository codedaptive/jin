use super::{runs_checks_from, RunCount, RunsCheck};
use crate::report::{CheckReport, Verdict};

#[test]
fn wo_cli_67_runs_checks_from() {
    let report = |id: &str, receipt: Option<&str>, answered| CheckReport { id: id.into(), receipt: receipt.map(str::to_owned), answered, verdict: Verdict::Unproven, ..Default::default() };
    let count = |id: &str, receipt: &str| RunCount { check: id.into(), receipt: receipt.into(), started_ms: 123, wall_seconds: Some(2.5), ..Default::default() };
    let expected = |id: &str, receipt: Option<&str>, answered, measured: bool| RunsCheck { check: id.into(), receipt: receipt.map(str::to_owned), answered, verdict: "unproven".into(), started_ms: measured.then_some(123), wall_seconds: measured.then_some(2.5) };
    let rows = [
        (vec![report("a", Some("r"), false)], vec![count("a", "r")], vec![expected("a", Some("r"), false, true)]),
        (vec![report("a", Some("r"), true)], vec![count("a", "r")], vec![expected("a", Some("r"), true, true)]),
        (vec![report("a", None, false)], vec![count("a", "r")], vec![expected("a", None, false, false)]),
        (vec![report("a", Some("r"), true)], vec![count("a", "other")], vec![expected("a", Some("r"), true, false)]),
        (vec![report("b", Some("s"), true), report("a", Some("r"), false)], vec![count("a", "r"), count("b", "s")], vec![expected("b", Some("s"), true, true), expected("a", Some("r"), false, true)]),
    ];
    for (reports, counts, expected) in rows {
        assert_eq!(runs_checks_from(&reports, &counts), expected, "{reports:?}");
    }
}
