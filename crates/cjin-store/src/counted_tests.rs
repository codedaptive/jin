// codechi:test zut
use super::{counted, Counted, Observation};
use crate::Unusable;

#[test]
fn keeps_non_skips_in_order_and_reports_unreadable_output() {
    let row = |id: &str, outcome: &str| Observation { id: id.into(), outcome: outcome.into(), cjin: None };
    let rows = [row("skip", "skipped"), row("pytest", "error"), row("legacy", "error"),
        row("real", "error"), row("z", "pass"), row("a", "fail"),
        row("missing", "error"), row("unusable", "error"), row("empty", "error")];
    let [skip, pytest, legacy, real, z, a, missing, unusable, empty] = &rows;
    for (seen, expected) in [
        (vec![], Ok(Counted::Kept(vec![]))),
        (vec![skip], Ok(Counted::Kept(vec![]))),
        (vec![pytest], Ok(Counted::Kept(vec![pytest]))),
        (vec![legacy], Ok(Counted::Kept(vec![legacy]))),
        (vec![real], Ok(Counted::Kept(vec![real]))),
        (vec![empty], Ok(Counted::Kept(vec![empty]))),
        (vec![z, pytest, real, a], Ok(Counted::Kept(vec![z, pytest, real, a]))),
        (vec![missing, z], Ok(Counted::Kept(vec![z]))),
        (vec![z, missing, a], Ok(Counted::Kept(vec![z, a]))),
        (vec![z, missing], Ok(Counted::Missing("missing".into()))),
        (vec![z, missing, skip], Ok(Counted::Missing("missing".into()))),
        (vec![z, missing, pytest], Ok(Counted::Kept(vec![z, pytest]))),
        (vec![missing, unusable], Err(Unusable::new("deadline").to_string())),
        (vec![unusable, z], Err(Unusable::new("deadline").to_string())),
        (vec![unusable, missing], Ok(Counted::Missing("missing".into()))),
    ] {
        let result = counted(seen.iter().copied(), |id| match id {
            "pytest" => Ok(Some("1 skipped in 1s".into())),
            "legacy" => Ok(Some("the test was skipped when run".into())),
            "real" => Ok(Some("assertion failed".into())),
            "empty" => Ok(None),
            "unusable" => Err(Unusable::new("deadline").to_string()),
            _ => Err("unreadable".to_string()),
        });
        assert_eq!(result, expected, "{seen:?}");
    }
}
