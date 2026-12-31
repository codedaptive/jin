// codechi:test zut
use super::{counted, Counted, Observation};
use crate::{RecordTime, Unusable};

#[test]
fn reads_each_observation_output_once() {
    let row = |id: &str, outcome: &str, time| Observation {
        id: id.into(), outcome: outcome.into(), cjin: None, time: RecordTime::At(time), reason: None, duration_ms: None,
    };
    let rows = [row("fail", "fail", 6), row("skip", "skipped", 5), row("unread", "error", 4),
        row("gone", "error", 3)];
    let calls = std::cell::RefCell::new(std::collections::BTreeMap::new());
    counted("rs:a/test/target::a", &rows, |id| {
        *calls.borrow_mut().entry(id.to_string()).or_insert(0) += 1;
        match id {
            "gone" => Ok(None),
            "unread" => Err("unreadable".to_string()),
            _ => Ok(Some("output".into())),
        }
    }).unwrap();
    assert_eq!(*calls.borrow(), std::collections::BTreeMap::from([
        ("fail".to_string(), 1), ("gone".to_string(), 1),
        ("skip".to_string(), 1), ("unread".to_string(), 1),
    ]));
}

#[test]
fn keeps_non_skips_in_order_and_reports_unreadable_output() {
    let row = |id: &str, outcome: &str, time| Observation { id: id.into(), outcome: outcome.into(), cjin: None, time: RecordTime::At(time), reason: None, duration_ms: None };
    let rows = [row("skip", "skipped", 1), row("pytest", "error", 2), row("legacy", "skipped", 6),
        row("real", "error", 7), row("z", "pass", 5), row("a", "fail", 9),
        row("missing", "error", 3), row("unusable", "error", 0), row("empty", "error", 12), row("older", "error", 4),
        row("gone-pass", "pass", 14), row("damaged-fail", "fail", 12), row("new-pass", "pass", 13), row("damaged-pass", "pass", 15)];
    let [skip, pytest, legacy, real, z, a, missing, unusable, empty, older, gone_pass, damaged_fail, new_pass, damaged_pass] = &rows;
    let late_skip = row("late-skip", "skipped", 10);
    let late_pytest = row("pytest", "error", 6);
    let later_pytest = row("pytest", "error", 11);
    let late_missing = row("missing", "error", 8);
    let early_older = row("older", "error", 2);
    let newest_missing = row("missing", "error", 11);
    let late_unusable = row("unusable", "error", 11);
    let mixed_skip = row("skip", "skipped", 6);
    let mixed_missing = row("missing", "error", 7);
    let mixed_pytest = row("pytest", "error", 8);
    let mixed_real = row("real", "error", 9);
    let mixed_a = row("a", "fail", 10);
    let mixed_legacy = row("legacy", "skipped", 11);
    let tie_z = row("tie-z", "error", 14);
    let tie_a = row("tie-a", "error", 14);
    let tie_kept = row("a", "fail", 14);
    let tie_fail_z = row("z", "fail", 14);
    let tie_missing = row("missing", "error", 14);
    let tie_pass = row("z", "pass", 14);
    let tie_skip = row("skip", "skipped", 14);
    let tie_late_skip = row("late-skip", "skipped", 14);
    let tie_real = row("real", "error", 14);
    let unreadable_kept = Observation { time: RecordTime::Unreadable, ..row("a", "fail", 0) };
    let unreadable_missing = Observation { time: RecordTime::Unreadable, ..row("missing", "error", 0) };
    for (case, seen, expected) in [
        ("empty", vec![], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        ("gone pass", vec![gone_pass], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        ("damaged fail", vec![damaged_fail], Ok(Counted::Missing(vec![("damaged-fail".into(), "unreadable".into())]))),
        ("damaged pass", vec![damaged_pass], Ok(Counted::Missing(vec![("damaged-pass".into(), "unreadable".into())]))),
        ("gone error", vec![empty], Ok(Counted::Kept { kept: vec![], unread: vec![] })),
        ("skip", vec![skip], Ok(Counted::Skipped(skip))),
        ("pytest skip", vec![pytest], Ok(Counted::Skipped(pytest))),
        ("legacy skip", vec![legacy], Ok(Counted::Skipped(legacy))),
        ("newer plain skip", vec![legacy, &late_skip], Ok(Counted::Skipped(&late_skip))),
        ("newer legacy skip", vec![skip, legacy], Ok(Counted::Skipped(legacy))),
        ("newer pytest skip", vec![skip, pytest], Ok(Counted::Skipped(pytest))),
        ("pass between skips", vec![skip, z, legacy], Ok(Counted::Skipped(legacy))),
        ("gone pass after skip", vec![skip, gone_pass], Ok(Counted::Skipped(skip))),
        ("error", vec![real], Ok(Counted::Kept { kept: vec![real], unread: vec![] })),
        ("pass then skip", vec![z, &late_skip], Ok(Counted::Skipped(&late_skip))),
        ("tied pass then skip", vec![&tie_pass, &tie_skip], Ok(Counted::Skipped(&tie_skip))),
        ("tied skip then pass", vec![&tie_skip, &tie_pass], Ok(Counted::Skipped(&tie_skip))),
        ("tied skip then late-skip", vec![&tie_skip, &tie_late_skip], Ok(Counted::Skipped(&tie_late_skip))),
        ("tied late-skip then skip", vec![&tie_late_skip, &tie_skip], Ok(Counted::Skipped(&tie_late_skip))),
        ("tied fails z then a", vec![&tie_fail_z, &tie_kept], Ok(Counted::Kept { kept: vec![&tie_fail_z, &tie_kept], unread: vec![] })),
        ("tied fails a then z", vec![&tie_kept, &tie_fail_z], Ok(Counted::Kept { kept: vec![&tie_fail_z, &tie_kept], unread: vec![] })),
        ("tied fail and skip", vec![&tie_kept, &tie_skip], Ok(Counted::Kept { kept: vec![&tie_kept], unread: vec![] })),
        ("tied error and skip", vec![&tie_real, &tie_skip], Ok(Counted::Kept { kept: vec![&tie_real], unread: vec![] })),
        ("fail then skip", vec![a, &late_skip], Ok(Counted::Kept { kept: vec![a], unread: vec![] })),
        ("error then skip", vec![real, &late_skip], Ok(Counted::Kept { kept: vec![real], unread: vec![] })),
        ("pass skip pass", vec![z, &late_skip, new_pass], Ok(Counted::Kept { kept: vec![new_pass], unread: vec![] })),
        ("pass fail skip", vec![z, a, &late_skip], Ok(Counted::Kept { kept: vec![a], unread: vec![] })),
        ("pytest skip then pass", vec![pytest, z], Ok(Counted::Kept { kept: vec![z], unread: vec![] })),
        ("mixed skips", vec![z, &late_pytest, real, a], Ok(Counted::Kept { kept: vec![real, a], unread: vec![] })),
        ("older unread", vec![missing, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("missing".into(), "unreadable".into())] })),
        ("unread between results", vec![z, &late_missing, a], Ok(Counted::Kept { kept: vec![z, a], unread: vec![("missing".into(), "unreadable".into())] })),
        ("unread sorted by time", vec![&early_older, missing, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("missing".into(), "unreadable".into()), ("older".into(), "unreadable".into())] })),
        ("all unread", vec![missing, older], Ok(Counted::Missing(vec![("older".into(), "unreadable".into()), ("missing".into(), "unreadable".into())]))),
        ("unread before pass", vec![missing, older, z], Ok(Counted::Kept { kept: vec![z], unread: vec![("older".into(), "unreadable".into()), ("missing".into(), "unreadable".into())] })),
        ("unread ties by id", vec![&tie_z, &tie_a], Ok(Counted::Missing(vec![("tie-a".into(), "unreadable".into()), ("tie-z".into(), "unreadable".into())]))),
        ("tied kept then unread", vec![&tie_kept, &tie_missing], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("tied unread then kept", vec![&tie_missing, &tie_kept], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("reversed newer kept", vec![a, &late_missing, z], Ok(Counted::Kept { kept: vec![z, a], unread: vec![("missing".into(), "unreadable".into())] })),
        ("newer unread reversed", vec![&late_missing, z], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("unreadable damaged time", vec![z, &unreadable_missing], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("tied unreadable times", vec![&unreadable_missing, &unreadable_kept], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("unreadable kept time", vec![&unreadable_kept, &late_missing], Ok(Counted::Kept { kept: vec![&unreadable_kept], unread: vec![("missing".into(), "unreadable".into())] })),
        ("newer unread", vec![z, &late_missing], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("newer unread and skip", vec![z, &late_missing, &late_skip], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("newer unread and pytest skip", vec![z, &late_missing, &later_pytest], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into())]))),
        ("mixed unread and skips", vec![older, z, &mixed_skip, &mixed_missing, &mixed_pytest, &mixed_real, &mixed_a, &mixed_legacy, empty], Ok(Counted::Kept { kept: vec![&mixed_real, &mixed_a], unread: vec![("missing".into(), "unreadable".into()), ("older".into(), "unreadable".into())] })),
        ("newest unread after skips", vec![older, z, &late_pytest, a, &late_skip, &newest_missing], Ok(Counted::Missing(vec![("missing".into(), "unreadable".into()), ("older".into(), "unreadable".into())]))),
        ("newest unusable", vec![missing, &late_unusable], Err(Unusable::new("deadline").to_string())),
        ("older unusable with pass", vec![unusable, z], Err(Unusable::new("deadline").to_string())),
        ("older unusable with unread", vec![unusable, missing], Err(Unusable::new("deadline").to_string())),
    ] {
        let result = counted("rs:a/test/target::a", seen.iter().copied(), |id| match id {
            "pytest" => Ok(Some("the runner did not run exactly one test: 1 skipped".into())),
            "legacy" => Ok(Some("the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored".into())),
            "real" | "z" | "a" | "new-pass" | "skip" | "late-skip" => Ok(Some("assertion failed".into())),
            "empty" | "gone-pass" => Ok(None),
            "unusable" => Err(Unusable::new("deadline").to_string()),
            _ => Err("unreadable".to_string()),
        });
        assert_eq!(result, expected, "{case}: {seen:?}");
    }
}
