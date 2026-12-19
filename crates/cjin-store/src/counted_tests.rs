// codechi:test zut
use super::{counted, Observation};

#[test]
fn keeps_non_skips_in_order_and_propagates_output_errors() {
    let row = |id: &str, outcome: &str| Observation { id: id.into(), outcome: outcome.into() };
    for (seen, expected) in [
        (vec![row("skip", "skipped")], Ok(vec![])),
        (vec![row("pytest", "error")], Ok(vec![])),
        (vec![row("legacy", "error")], Ok(vec![])),
        (vec![row("real", "error")], Ok(vec!["real"])),
        (vec![row("z", "pass"), row("pytest", "error"), row("real", "error"), row("a", "fail")],
            Ok(vec!["z", "real", "a"])),
        (vec![row("missing", "error")], Err("unreadable")),
    ] {
        let kept = counted(&seen, |id| match id {
            "pytest" => Ok(Some("1 skipped in 1s".into())),
            "legacy" => Ok(Some("the test was skipped when run".into())),
            "real" => Ok(Some("assertion failed".into())),
            _ => Err("unreadable"),
        });
        assert_eq!(kept.map(|rows| rows.into_iter().map(|r| r.id.as_str()).collect::<Vec<_>>()), expected, "{seen:?}");
    }
}
