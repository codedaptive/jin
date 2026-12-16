// codechi:test zut
//! The draft, the reach between zones, the advice and the report (ruling 46), on plain data.
use cjin_cases::ZoneConfig;
use cjin_zonemap::{advice, draft, reaches, report, zone_tables, Survey};

fn zone(name: &str, path: &str) -> ZoneConfig {
    ZoneConfig { name: name.into(), paths: vec![path.into()] }
}

/// Zones a and b, cargo packages where a depends on b; a's source and its zut test use b, and Ting also reports b's
/// source using a, which b's dependencies rule out.
fn survey() -> Survey {
    let mut survey = Survey {
        zones: vec![zone("a", "crates/a"), zone("b", "crates/b")],
        files: ["crates/a/src/lib.rs", "crates/a/tests/t.rs", "crates/b/src/lib.rs", "README.md"].map(String::from).to_vec(),
        above: vec!["rit".into()],
        units: vec![("crates/a".into(), Some(vec!["crates/b".into()])), ("crates/b".into(), Some(Vec::new()))],
        ..Survey::default()
    };
    survey.used.insert("b".into(), ["crates/a/src/lib.rs", "crates/a/tests/t.rs"].map(String::from).into());
    survey.used.insert("a".into(), ["crates/b/src/lib.rs"].map(String::from).into());
    survey.zone_tests.insert("crates/a/tests/t.rs".into(), "zut".into());
    survey
}

#[test]
fn draft_makes_one_zone_per_unit_and_says_which_it_left_out() {
    let units = [("app", ""), ("a", "crates/a"), ("b", "crates/b"), ("inner", "crates/a/inner"), ("a", "other/a")]
        .map(|(n, f)| (n.to_string(), f.to_string()));
    let (zones, left) = draft(&units);
    assert_eq!(zones, vec![zone("a", "crates/a"), zone("b", "crates/b"), zone("a-a", "other/a")]);
    assert!(left[0].starts_with("app sits at the repository's top"), "{left:?}");
    assert!(left[1].starts_with("inner (crates/a/inner) lies inside zone a's folder"), "{left:?}");
    let tables = zone_tables(&zones);
    assert!(tables.contains("[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n"), "{tables}");
}

#[test]
fn a_use_the_packages_rule_out_is_not_counted() {
    let found = reaches(&survey());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].from.as_str(), found[0].into.as_str()), ("a", "b"));
    assert_eq!(found[0].files.len(), 2);
    assert_eq!(found[0].tests, ["crates/a/tests/t.rs"]);
}

#[test]
fn a_zone_test_using_another_zone_and_zones_using_each_other_are_to_merge() {
    let mut survey = survey();
    let advised = advice(&survey, &reaches(&survey));
    assert_eq!(advised.merges.len(), 1);
    assert!(advised.merges[0].2[0].starts_with("1 test file of a, declared zut, uses b's code directly"), "{:?}", advised.merges);
    assert_eq!(advised.groups, vec![("b".to_string(), vec!["a".to_string(), "b".to_string()])]);
    survey.units.clear();
    survey.zone_tests.clear();
    let advised = advice(&survey, &reaches(&survey));
    assert!(advised.merges[0].2[0].contains("a and b use each other"), "{:?}", advised.merges);
    survey.used.remove("a");
    let advised = advice(&survey, &reaches(&survey));
    assert!(advised.merges.is_empty());
    assert_eq!(advised.alone.len(), 1, "product code of one zone using another is left alone");
}

#[test]
fn the_report_gives_the_map_the_reach_then_the_steps_and_the_same_every_time() {
    let survey = survey();
    let text = report(&survey);
    assert_eq!(text, report(&survey));
    let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{part} missing: {text}"));
    assert!(at("The zone map") < at("How far each zone reaches") && at("How far each zone reaches") < at("What to do next"), "{text}");
    for part in ["  a: crates/a (2 files, 1 declaring a zone level)", "1 files lie in no zone", "Measured: for each zone B",
        "Left out: 1 uses", "  1. a -> b: 2 of 2 files, 1 test: crates/a/src/lib.rs, crates/a/tests/t.rs",
        "1. Consider merging these 1 pairs", "paths = [\"crates/a\", \"crates/b\"]", "cjin prove --level rit --plan"] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn with_no_pair_to_merge_the_steps_say_so() {
    let mut survey = survey();
    survey.zone_tests.clear();
    let text = report(&survey);
    assert!(text.contains("1. No pair needs merging"), "{text}");
    assert!(text.contains("Leave the other 1 pairs alone"), "{text}");
}
