// codechi:test zut
use super::{counted, Counted, Observation};
use crate::{RecordTime, Unusable};

#[test]
fn keeps_non_skips_in_order_and_reports_unreadable_output() {
    let row = |id: &str, outcome: &str, time| Observation { id: id.into(), outcome: outcome.into(), cjin: None, time: RecordTime::At(time) };
    let rows = [row("skip", "skipped", 1), row("pytest", "error", 2), row("legacy", "error", 3),
        row("real", "error", 4), row("z", "pass", 5), row("a", "fail", 6),
        row("missing", "error", 7), row("unusable", "error", 8), row("empty", "error", 9), row("older", "error", 10)];
    let [skip, pytest, legacy, real, z, a, missing, unusable, empty, older] = &rows;
    let tie_z = row("tie-z", "error", 11);
    let tie_a = row("tie-a", "error", 11);
    let named = |ids: &[&str]| Ok(Counted::Missing(ids.iter().map(|id| (id.to_string(), "unreadable".to_string())).collect()));
    for (seen, expected) in [
        (vec![], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        (vec![skip], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        (vec![pytest], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        (vec![legacy], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        (vec![real], Ok(Counted::Kept { kept: vec![real], unread: vec![] })),
        (vec![empty], Ok(Counted::Kept { kept: vec![empty], unread: vec![] })),
        (vec![z, pytest, real, a], Ok(Counted::Kept { kept: vec![z, real, a], unread: vec![] })),
        (vec![missing, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("missing".into(), "unreadable".into())] })),
        (vec![z, missing, a], Ok(Counted::Kept { kept: vec![z, a], unread: vec![("missing".into(), "unreadable".into())] })),
        (vec![older, missing, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("older".into(), "unreadable".into()), ("missing".into(), "unreadable".into())] })),
        (vec![missing, older], named(&["older", "missing"])),
        (vec![missing, older, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("older".into(), "unreadable".into()), ("missing".into(), "unreadable".into())] })),
        (vec![&tie_z, &tie_a], named(&["tie-a", "tie-z"])),
        (vec![z, missing], named(&["missing"])),
        (vec![z, missing, skip], named(&["missing"])),
        (vec![z, missing, pytest], named(&["missing"])),
        (vec![older, z, skip, missing, pytest, real, a, legacy, empty], Ok(Counted::Kept { kept: vec![z, real, a, empty], unread: vec![("older".into(), "unreadable".into()), ("missing".into(), "unreadable".into())] })),
        (vec![older, z, pytest, a, skip, missing], named(&["older", "missing"])),
        (vec![missing, unusable], Err(Unusable::new("deadline").to_string())),
        (vec![unusable, z], Err(Unusable::new("deadline").to_string())),
        (vec![unusable, missing], Err(Unusable::new("deadline").to_string())),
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
