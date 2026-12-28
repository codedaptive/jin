// codechi:test zut
//! The draft, the reach between zones, the advice and the report (ruling 46), on plain data.
use cjin_cases::ZoneConfig;
use cjin_zonemap::{advice, draft, reaches, report, zone_tables, Survey};

fn zone(name: &str, path: &str) -> ZoneConfig {
    ZoneConfig { name: name.into(), paths: vec![path.into()], shared: false }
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

/// Ruling 62: a's zut test using b is no reason to merge (its two fixes are named); a's code and b's code using each
/// other is, with the merged zone's size, and a warning in the same line when it holds over a third of the files.
#[test]
fn r62_only_zones_whose_code_uses_each_other_are_merged_and_a_test_using_another_zone_gets_its_fixes() {
    let mut survey = survey();
    let advised = advice(&survey, &reaches(&survey));
    assert!(advised.merges.is_empty(), "a test using another zone was advised as a merge: {:?}", advised.merges);
    assert_eq!(advised.tests.len(), 1, "{advised:?}");
    let line = &advised.tests[0].1;
    for part in ["1 test file of a uses b's code directly (crates/a/tests/t.rs)", "declare it at a level above the zones (codechi:test rit)",
        "or test b's code through a stand-in in a"] {
        assert!(line.contains(part), "{part}: {line}");
    }
    let mut settled = survey.clone();
    settled.above_tests.insert("crates/a/tests/t.rs".into());
    assert!(advice(&settled, &reaches(&settled)).tests.is_empty(), "a test already declared above the zones was named");
    survey.units.clear();
    let advised = advice(&survey, &reaches(&survey));
    assert_eq!(advised.merges.len(), 1, "{advised:?}");
    let why = &advised.merges[0].2[0];
    assert!(why.starts_with("a's code uses b's (1 file) and b's code uses a's (1 file), not counting tests"), "{why}");
    assert!(why.contains("Merged they make one zone of 3 files. Warning: that is more than a third of the repository's 4 files"), "{why}");
    survey.files.extend((0..20).map(|n| format!("docs/{n}.md")));
    let advised = advice(&survey, &reaches(&survey));
    assert!(advised.merges[0].2[0].ends_with("Merged they make one zone of 3 files of the repository's 24."), "{:?}", advised.merges);
    survey.used.get_mut("a").unwrap().clear();
    survey.used.get_mut("a").unwrap().insert("crates/b/tests/u.rs".into());
    survey.files.push("crates/b/tests/u.rs".into());
    survey.tests.insert("crates/b/tests/u.rs".into());
    let advised = advice(&survey, &reaches(&survey));
    assert!(advised.merges.is_empty(), "a use by a test file in one direction made a merge: {:?}", advised.merges);
    assert_eq!(advised.alone.len(), 1, "product code of one zone using another is left alone");
}

#[test]
fn r62_a_use_ting_bound_by_name_only_counts_toward_no_advice() {
    use cjin_zonemap::{placements, proposed_level};
    let mut survey = survey();
    survey.units.clear();
    assert_eq!(advice(&survey, &reaches(&survey)).merges.len(), 1, "sure uses in both directions warrant a merge");
    survey.uncertain.insert("a".into(), survey.used.remove("a").unwrap());
    assert!(advice(&survey, &reaches(&survey)).merges.is_empty(), "a name-only return use cannot justify a merge");

    let test = "crates/a/tests/t.rs";
    assert_eq!(proposed_level(&survey, test, false, "zut", "zit", "rit"), "rit", "a sure use crosses zones");
    survey.used.get_mut("b").unwrap().remove(test);
    survey.uncertain.insert("b".into(), [test.to_string()].into());
    assert!(advice(&survey, &reaches(&survey)).tests.is_empty(), "a name-only use must not name the test in advice");
    assert_eq!(proposed_level(&survey, test, false, "zut", "zit", "rit"), "zut", "a name-only use cannot raise the level");

    let loose = ["tests/test_b.py", "tests/test_none.py"].map(String::from);
    survey.files.extend(loose.clone());
    survey.used.get_mut("b").unwrap().insert("tests/test_b.py".into());
    survey.uncertain.get_mut("a").unwrap().extend(loose.clone());
    let (placed, outside) = placements(&survey, &loose.into());
    assert_eq!(placed, [("b".into(), "tests/test_b.py".into())], "only the sure use decides placement");
    assert_eq!(outside, [("tests/test_none.py".into(), vec![])], "a name-only use leaves the file outside with no zones");

    let text = report(&survey);
    assert!(text.contains("b -> a: 0 of 1 files; 1 more bound by name only:"), "missing name-only pair: {text}");
    assert!(text.contains("       crates/b/src/lib.rs (bound by name only)\n"), "missing name-only source: {text}");
    assert!(text.contains("       crates/a/tests/t.rs (test) (bound by name only)\n"), "missing name-only test: {text}");
    assert!(text.contains("  1 of the 2 ordered pairs of zones do not reach each other.\n"), "a name-only pair counted as reaching: {text}");
}

/// Ruling 63: a test using one source file of its own zone is proposed at the lowest level, one using several at the
/// zone level, one using another zone above the zones.
#[test]
fn r63_the_proposed_level_follows_what_the_test_was_measured_to_use() {
    use cjin_zonemap::proposed_level;
    let mut survey = survey();
    survey.files.extend(["crates/b/tests/one.rs", "crates/b/tests/two.rs"].map(String::from));
    survey.own.insert("crates/b/tests/one.rs".into(), 1);
    survey.own.insert("crates/b/tests/two.rs".into(), 2);
    assert_eq!(proposed_level(&survey, "crates/b/tests/one.rs", false, "zut", "zit", "rit"), "zut");
    assert_eq!(proposed_level(&survey, "crates/b/tests/two.rs", false, "zut", "zit", "rit"), "zit");
    assert_eq!(proposed_level(&survey, "crates/a/tests/t.rs", false, "zut", "zit", "rit"), "rit", "it uses b, another zone");
    assert_eq!(proposed_level(&survey, "README.md", false, "zut", "zit", "rit"), "rit", "in no zone");
}

#[test]
fn the_report_gives_the_map_the_reach_then_the_steps_and_the_same_every_time() {
    let survey = survey();
    let text = report(&survey);
    assert_eq!(text, report(&survey));
    let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{part} missing: {text}"));
    assert!(at("The zone map") < at("How far each zone reaches") && at("How far each zone reaches") < at("What to do next"), "{text}");
    for part in ["  a: crates/a (2 files, 1 declaring a zone level)", "1 files lie in no zone", "Measured: for each zone B",
        "Left out: 1 uses", "  1. a -> b: 2 of 2 files, 1 test:\n       crates/a/src/lib.rs\n       crates/a/tests/t.rs (test)\n",
        "1. No pair needs merging", "2. Test files that use another zone's code (1 pairs)", "or test b's code through a stand-in in a",
        "cjin prove --level rit --plan"] {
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

#[test]
fn the_report_names_every_connecting_file_and_every_build_unit() {
    let mut survey = survey();
    let many: Vec<String> = (0..6).map(|n| format!("crates/a/src/m{n}.rs")).collect();
    survey.files.extend(many.iter().cloned());
    survey.used.get_mut("b").unwrap().extend(many.iter().cloned());
    survey.units.push((String::new(), None));
    survey.units.push(("crates/a/inner".into(), None));
    survey.names = [("", "app"), ("crates/a", "a"), ("crates/b", "b"), ("crates/a/inner", "inner")]
        .map(|(f, n)| (f.to_string(), n.to_string())).into();
    let text = report(&survey);
    for file in &many {
        assert!(text.contains(&format!("       {file}\n")), "{file} missing: {text}");
    }
    for unit in ["The build units the runners list (4)", "    app (the repository's top): in no zone", "    a (crates/a): in zone a",
        "    inner (crates/a/inner): in zone a", "    b (crates/b): in zone b"] {
        assert!(text.contains(unit), "{unit}: {text}");
    }
}

#[test]
fn the_merge_and_the_split_are_written_out_even_with_no_pair_to_merge() {
    let mut survey = survey();
    survey.zone_tests.clear();
    survey.files.extend(["crates/b/src/one/x.rs", "crates/b/src/two/y.rs"].map(String::from));
    let text = report(&survey);
    assert!(text.contains("1. No pair needs merging"), "{text}");
    assert!(text.contains("For example (no merge is advised), merging a and b is written:\n       [[zone]]\n       name = \"a\"\n       paths = [\"crates/a\", \"crates/b\"]\n     and delete the [[zone]] tables named b."), "{text}");
    assert!(text.contains("For example, splitting a by its folders is written:\n       [[zone]]\n       name = \"a-src\""), "{text}");
}

#[test]
fn with_one_zone_both_examples_are_still_written_out() {
    let mut survey = survey();
    survey.zones.truncate(1);
    survey.used.clear();
    survey.zone_tests.clear();
    let text = report(&survey);
    assert!(text.contains("merging zones first and second is written:\n       [[zone]]\n       name = \"first\""), "{text}");
    assert!(text.contains("For example, splitting a by its folders is written:") || text.contains("For example:\n       [[zone]]"), "{text}");
}

#[test]
fn a_test_beside_the_code_goes_to_the_one_zone_it_uses_and_one_using_two_stays_outside() {
    use cjin_zonemap::{add_paths, placements, proposed_level};
    let mut survey = survey();
    survey.files.extend(["tests/test_b.py", "tests/test_both.py", "Tests/ATests/x.swift"].map(String::from));
    survey.used.get_mut("b").unwrap().extend(["tests/test_b.py".to_string(), "tests/test_both.py".to_string()]);
    survey.used.get_mut("a").unwrap().extend(["tests/test_both.py".to_string(), "Tests/ATests/x.swift".to_string()]);
    survey.units.push(("Tests/ATests".into(), Some(vec!["crates/a".into()])));
    let tests = ["tests/test_b.py", "tests/test_both.py", "Tests/ATests/x.swift", "crates/a/tests/t.rs"].map(String::from).into();
    let (placed, outside) = placements(&survey, &tests);
    assert_eq!(placed, [("a".to_string(), "Tests".to_string()), ("b".to_string(), "tests/test_b.py".to_string())], "ruling 90: Tests holds no other file");
    assert_eq!(outside, [("tests/test_both.py".to_string(), vec!["a".to_string(), "b".to_string()])]);
    assert_eq!(proposed_level(&survey, "tests/test_b.py", true, "zut", "zit", "rit"), "zut");
    assert_eq!(proposed_level(&survey, "tests/test_both.py", false, "zut", "zit", "rit"), "rit");
    assert_eq!(proposed_level(&survey, "crates/a/tests/t.rs", false, "zut", "zit", "rit"), "rit", "it uses b, another zone");
    let text = "levels = [\"zut\"]\n\n[[zone]]\nname = \"a\"\npaths = [\"crates/a\"]\n\n[[zone]]\nname = \"b\"\npaths = [\"crates/b\"]\n";
    let edited = add_paths(text, &placed).unwrap();
    assert!(edited.contains("name = \"a\"\npaths = [\"crates/a\", \"Tests\"]") && edited.contains("paths = [\"crates/b\", \"tests/test_b.py\"]"), "{edited}");
    assert_eq!(add_paths(text, &[("c".to_string(), "x".to_string())]), None);
}

/// A test target depending on zones a and b holds two test files: one uses only a, the other a and b. Each is
/// measured by itself: the first is placed in a alone, the second stays outside; the target's folder is not placed
/// whole. A use the unit rules out (a test target depending only on a, said to use b) is dropped.
#[test]
fn each_test_file_is_measured_by_itself_and_a_use_its_unit_rules_out_is_dropped() {
    use cjin_zonemap::{placements, proposed_level, zones_used};
    let mut survey = survey();
    survey.files.extend(["Tests/ABTests/one.swift", "Tests/ABTests/two.swift", "Tests/ATests/x.swift"].map(String::from));
    survey.units.push(("Tests/ABTests".into(), Some(vec!["crates/a".into(), "crates/b".into()])));
    survey.units.push(("Tests/ATests".into(), Some(vec!["crates/a".into()])));
    survey.used.get_mut("a").unwrap().extend(["Tests/ABTests/one.swift", "Tests/ABTests/two.swift", "Tests/ATests/x.swift"].map(String::from));
    survey.used.get_mut("b").unwrap().extend(["Tests/ABTests/two.swift", "Tests/ATests/x.swift"].map(String::from));
    assert_eq!(zones_used(&survey, "Tests/ATests/x.swift"), ["a".to_string()].into(), "a use its unit's dependencies rule out was kept");
    let tests = ["Tests/ABTests/one.swift", "Tests/ABTests/two.swift", "Tests/ATests/x.swift"].map(String::from).into();
    let (placed, outside) = placements(&survey, &tests);
    assert_eq!(placed, [("a".to_string(), "Tests/ABTests/one.swift".to_string()), ("a".to_string(), "Tests/ATests".to_string())]);
    assert_eq!(outside, [("Tests/ABTests/two.swift".to_string(), vec!["a".to_string(), "b".to_string()])]);
    assert_eq!(proposed_level(&survey, "Tests/ABTests/one.swift", true, "zut", "zit", "rit"), "zut", "its target's other dependency was counted");
}

/// Ruling 90: tests that all go to one zone are placed as their folder, and the split example never puts a path of
/// tests alone, nor a folder of tests alone, in a zone of its own.
#[test]
fn r90_a_folder_of_tests_is_placed_whole_and_no_split_separates_code_from_its_tests() {
    use cjin_zonemap::placements;
    let mut survey = survey();
    survey.files.extend(["tests/__init__.py", "tests/unit/test_1.py", "tests/unit/test_2.py", "tests/other/test_3.py"].map(String::from));
    survey.used.get_mut("a").unwrap().extend(["tests/unit/test_1.py", "tests/unit/test_2.py"].map(String::from));
    survey.used.get_mut("b").unwrap().insert("tests/other/test_3.py".to_string());
    let tests = ["tests/unit/test_1.py", "tests/unit/test_2.py", "tests/other/test_3.py"].map(String::from).into();
    let (placed, _) = placements(&survey, &tests);
    assert_eq!(placed, [("b".to_string(), "tests/other".to_string()), ("a".to_string(), "tests/unit".to_string())]);
    survey.tests = tests;
    survey.zones[0].paths.push("tests/unit".into());
    let text = report(&survey);
    assert!(!text.contains("paths = [\"tests/unit\"]"), "{text}");
}

#[test]
fn trial5_the_split_example_keeps_fixtures_and_helpers_of_tests_with_their_code() {
    let survey = |zone_name: &str, path: &str, files: &[&str], tests: &[&str]| Survey {
        zones: vec![zone(zone_name, path)],
        files: files.iter().map(|f| f.to_string()).collect(),
        tests: tests.iter().map(|f| f.to_string()).collect(),
        above: vec!["rit".into()],
        ..Survey::default()
    };
    let rust = survey("lattice-lib", "lattice-lib/rust", &[
        "lattice-lib/rust/src/lib.rs", "lattice-lib/rust/tests/check.rs", "lattice-lib/rust/tests/fixtures/sample.json",
        "lattice-lib/rust/tests/common/mod.rs",
    ], &["lattice-lib/rust/tests/check.rs"]);
    let text = report(&rust);
    assert!(!text.contains("splitting lattice-lib"), "{text}");
    let swift = survey("ContextDistillLib", "ContextDistillLib", &[
        "ContextDistillLib/Sources/ContextDistillLib/Core.swift", "ContextDistillLib/Tests/ContextDistillLibTests/CoreTests.swift",
        "ContextDistillLib/Tests/TestSupport/Fake.swift", "ContextDistillLib/Tests/Fixtures/oracle.json",
    ], &["ContextDistillLib/Tests/ContextDistillLibTests/CoreTests.swift"]);
    let text = report(&swift);
    assert!(!text.contains("splitting ContextDistillLib"), "{text}");
    let two = survey("pkg", "pkg", &["pkg/one/a.rs", "pkg/two/b.rs", "pkg/tests/check.rs", "pkg/tests/fixtures/x.json"], &["pkg/tests/check.rs"]);
    let text = report(&two);
    assert!(!text.contains("splitting pkg"), "{text}");
    let code = survey("pkg", "pkg", &["pkg/one/a.rs", "pkg/one/test_a.py", "pkg/two/b.rs"], &["pkg/one/test_a.py"]);
    let text = report(&code);
    assert!(!text.contains("splitting pkg"), "{text}");
    let apart = survey("pkg", "pkg", &["pkg/one/a.rs", "pkg/two/b.rs"], &[]);
    let text = report(&apart);
    assert!(text.contains("splitting pkg by its folders"), "{text}");
    let mut unit_only = survey("pkg", "pkg", &["pkg/Sources/Core.swift", "pkg/Support/Fake.swift"], &[]);
    unit_only.test_units.insert("pkg/Support".into());
    let text = report(&unit_only);
    assert!(!text.contains("splitting pkg"), "{text}");
}
