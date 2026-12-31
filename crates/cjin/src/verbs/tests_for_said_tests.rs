// codechi:test zut
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use super::tests_for_said::tests_for_said as subject;
use serde_json::{json, Value};

type Named = Vec<(&'static str, Reason)>;

fn tests_for_said(case: &str) {
    let tests = vec![json!({"file":"a.rs","outcome":"pass","test":"a::test"})];
    let (entries, tests_not_known, json_out, stdout, stderr): (Named, Named, bool, &str, Vec<&str>) = match case {
        "never_changed" => (vec![("a", Reason::Never), ("b", Reason::Changed)], vec![], false, "a.rs pass a::test\n", vec!["a: no stored results; prove lists and runs its tests", "b: changed since its stored results; prove runs them again"]),
        "not_checked_one" => (vec![("a", Reason::NotChecked)], vec![], false, "a.rs pass a::test\n", vec!["1 file left out because it was not checked in time; the same command checks it again"]),
        "not_checked_three" => (vec![("a", Reason::NotChecked), ("b", Reason::NotChecked), ("c", Reason::NotChecked)], vec![], false, "a.rs pass a::test\n", vec!["3 files left out because they were not checked in time; the same command checks them again"]),
        "unusable_two" => (vec![("a", Reason::StoreUnusable), ("b", Reason::StoreUnusable)], vec![], false, "a.rs pass a::test\n", vec!["2 files left out because Jin could not use its store; the same command checks them again"]),
        "unplaced" => (vec![("a", Reason::Never), ("b", Reason::NotChecked)], vec![("u1", Reason::Unplaced)], false, "a.rs pass a::test\n", vec!["1 test left out: its file is not known until a prove stores it.", "a: no stored results; prove lists and runs its tests", "1 file left out because it was not checked in time; the same command checks it again"]),
        "json_all" => (vec![("a", Reason::Never), ("b", Reason::Changed), ("c", Reason::NotChecked), ("d", Reason::StoreUnusable)], vec![], true, r#"{"version":1,"tests":[{"file":"a.rs","outcome":"pass","test":"a::test"}],"not_known":[{"path":"a","reason":"never"},{"path":"b","reason":"changed"},{"path":"c","reason":"not-checked"},{"path":"d","reason":"store-unusable"}],"tests_not_known":[]}"#, vec!["a: no stored results; prove lists and runs its tests", "b: changed since its stored results; prove runs them again", "1 file left out because it was not checked in time; the same command checks it again", "1 file left out because Jin could not use its store; the same command checks it again"]),
        "json_empty" => (vec![], vec![], true, r#"{"version":1,"tests":[{"file":"a.rs","outcome":"pass","test":"a::test"}],"not_known":[],"tests_not_known":[]}"#, vec![]),
        "unreadable_tests" => (vec![("a", Reason::Never)], vec![("u1", Reason::Unplaced), ("r1", Reason::Unreadable), ("r2", Reason::Unreadable)], false, "a.rs pass a::test\n", vec!["1 test left out: its file is not known until a prove stores it.", "2 tests left out: their stored results cannot be read.", "a: no stored results; prove lists and runs its tests"]),
        "unreadable_tests_json" => (vec![], vec![("r1", Reason::Unreadable)], true, r#"{"version":1,"tests":[{"file":"a.rs","outcome":"pass","test":"a::test"}],"not_known":[],"tests_not_known":[{"test":"r1","reason":"unreadable"}]}"#, vec!["1 test left out: its stored results cannot be read."]),
        "unreadable" => (vec![("a", Reason::Unreadable)], vec![], false, "a.rs pass a::test\n", vec!["a: its stored results cannot be read"]),
        "no_level" => (vec![("a", Reason::NoLevel)], vec![], false, "a.rs pass a::test\n", vec!["a: its tests have no level to run at (rule 3.5)"]),
        "level" => (vec![("a", Reason::Level)], vec![], false, "a.rs pass a::test\n", vec!["a: tested only above zut"]),
        "unplaced_file" => (vec![("b", Reason::Unplaced)], vec![], false, "a.rs pass a::test\n", vec!["b: its tests are not placed yet; prove lists them"]),
        "no_store" => (vec![("a", Reason::Never)], vec![], false, "a.rs pass a::test\n", vec!["no store yet in this folder", "a: no stored results; prove lists and runs its tests"]),
        "ordered" => (vec![("u", Reason::StoreUnusable), ("l", Reason::Level), ("n", Reason::Never), ("p", Reason::Unplaced), ("c", Reason::Changed), ("t", Reason::NotChecked)], vec![("u1", Reason::Unplaced)], false, "a.rs pass a::test\n", vec!["no store yet in this folder", "1 test left out: its file is not known until a prove stores it.", "l: tested only above zut", "n: no stored results; prove lists and runs its tests", "p: its tests are not placed yet; prove lists them", "c: changed since its stored results; prove runs them again", "1 file left out because it was not checked in time; the same command checks it again", "1 file left out because Jin could not use its store; the same command checks it again"]),
        "json_new" => (vec![("a", Reason::Level), ("b", Reason::Unplaced)], vec![], true, r#"{"version":1,"tests":[{"file":"a.rs","outcome":"pass","test":"a::test"}],"not_known":[{"path":"a","reason":"level"},{"path":"b","reason":"unplaced"}],"tests_not_known":[]}"#, vec!["a: tested only above zut", "b: its tests are not placed yet; prove lists them"]),
        "json_tests_not_known" => (vec![], vec![("r1", Reason::Unreadable), ("u1", Reason::Unplaced)], true, r#"{"version":1,"tests":[{"file":"a.rs","outcome":"pass","test":"a::test"}],"not_known":[],"tests_not_known":[{"test":"r1","reason":"unreadable"},{"test":"u1","reason":"unplaced"}]}"#, vec!["1 test left out: its file is not known until a prove stores it.", "1 test left out: its stored results cannot be read."]),
        _ => unreachable!(),
    };
    let not_known: Vec<_> = entries.into_iter().map(|(path, reason)| NotKnown { path: path.into(), reason }).collect();
    let tests_not_known: Vec<_> = tests_not_known.into_iter().map(|(test, reason)| (test.to_string(), reason)).collect();
    let (actual, lines) = subject(&tests, &not_known, &tests_not_known, json_out, if case == "no_level" { None } else { Some("zut") }, matches!(case, "no_store" | "ordered"));
    if json_out {
        assert!(actual.ends_with('\n'), "{case}");
        assert_eq!(serde_json::from_str::<Value>(&actual).unwrap(), serde_json::from_str::<Value>(stdout).unwrap(), "{case}");
    } else {
        assert_eq!(actual, stdout, "{case}");
    }
    assert_eq!(lines, stderr, "{case}");
}

macro_rules! cases {
    ($($name:ident: $case:literal),+ $(,)?) => {$ (
        #[test]
        fn $name() { tests_for_said($case); }
    )+};
}

cases! {
    never_and_changed: "never_changed",
    not_checked_one: "not_checked_one",
    not_checked_three: "not_checked_three",
    store_unusable_two: "unusable_two",
    unplaced_and_not_known: "unplaced",
    json_all_reasons: "json_all",
    json_no_not_known: "json_empty",
    unreadable_tests_counted_beside_unplaced: "unreadable_tests",
    unreadable_tests_json: "unreadable_tests_json",
    level_file: "level",
    no_level_file: "no_level",
    unreadable_file: "unreadable",
    unplaced_file: "unplaced_file",
    missing_store_first: "no_store",
    all_stderr_kinds_in_order: "ordered",
    json_new_reasons: "json_new",
    json_tests_not_known: "json_tests_not_known",
}
