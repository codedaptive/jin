//! Tests of `definition_with_numbers`: expected bytes are written out by hand from the format in its doc comment.

use std::collections::BTreeMap;

use crate::{definition_with_numbers, Check, Cover, Kind, MeasureNumber};

fn base() -> Check {
    Check {
        id: "speed".to_string(),
        file: "tensile.toml".to_string(),
        line: 1,
        col: 1,
        run: vec!["cargo".to_string(), "test".to_string()],
        kind: Kind::Measure,
        runner: None,
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn test_base() -> Check {
    Check {
        id: "unit".to_string(),
        file: "tensile.toml".to_string(),
        line: 1,
        col: 1,
        run: vec!["cargo".to_string(), "test".to_string()],
        kind: Kind::Test,
        runner: None,
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn number(name: &str, min: Option<f64>, max: Option<f64>) -> MeasureNumber {
    MeasureNumber { name: name.to_string(), min, max }
}

fn three() -> Vec<MeasureNumber> {
    vec![number("ratio", Some(0.5), Some(41.0)), number("p50_ms", None, Some(40.0)), number("qps", Some(900.0), None)]
}

fn text(check: &Check, numbers: &[MeasureNumber]) -> String {
    String::from_utf8(definition_with_numbers(check, numbers)).unwrap()
}

const NINE: &str = "tensile-check-definition 2\nkind measure\nrunner -\nlevel -\nrun 2 5:cargo 4:test\n\
cover repository\nstarts -\nalso 0\nenv 0\n";

#[test]
fn a_measures_numbers_are_the_last_line() {
    let cases = [
        (three(), "numbers 3 6:p50_ms - 4044000000000000 3:qps 408c200000000000 - \
5:ratio 3fe0000000000000 4044800000000000\n"),
        (Vec::new(), "numbers 0\n"),
    ];
    for (numbers, line) in cases {
        assert_eq!(text(&base(), &numbers), format!("{NINE}{line}"), "{numbers:?}");
    }
}

#[test]
fn changing_a_number_changes_the_bytes() {
    let one = [number("p50_ms", Some(0.5), Some(40.0))];
    let rows = [
        ("min changed", vec![number("p50_ms", Some(41.0), Some(40.0))]),
        ("max changed", vec![number("p50_ms", Some(0.5), Some(41.0))]),
        ("limit removed", vec![number("p50_ms", None, Some(40.0))]),
        ("renamed", vec![number("p90_ms", Some(0.5), Some(40.0))]),
        ("added", vec![number("p50_ms", Some(0.5), Some(40.0)), number("qps", None, None)]),
    ];
    for (row, numbers) in rows {
        assert_ne!(text(&base(), &numbers), text(&base(), &one), "{row}");
    }
}

#[test]
fn an_absent_limit_is_not_zero() {
    let rows = [
        ("min", number("n", None, None), number("n", Some(0.0), None), "numbers 1 1:n 0000000000000000 -\n"),
        ("max", number("n", None, None), number("n", None, Some(0.0)), "numbers 1 1:n - 0000000000000000\n"),
    ];
    for (row, absent, zero, zero_line) in rows {
        assert_eq!(text(&base(), &[absent]), format!("{NINE}numbers 1 1:n - -\n"), "{row}");
        assert_eq!(text(&base(), &[zero]), format!("{NINE}{zero_line}"), "{row}");
    }
}

#[test]
fn negative_zero_is_written_as_zero() {
    let negative = [number("n", Some(-0.0), Some(-0.0))];
    assert_eq!(text(&base(), &negative), format!("{NINE}numbers 1 1:n 0000000000000000 0000000000000000\n"));
}

#[test]
fn the_order_numbers_are_given_in_does_not_count() {
    let mut reversed = three();
    reversed.reverse();
    assert_eq!(definition_with_numbers(&base(), &reversed), definition_with_numbers(&base(), &three()));
}

#[test]
fn a_check_that_is_not_a_measure_has_no_numbers_line() {
    let mut check = base();
    check.kind = Kind::Command;
    let expected = "tensile-check-definition 2\nkind command\nrunner -\nlevel -\nrun 2 5:cargo 4:test\n\
cover repository\nstarts -\nalso 0\nenv 0\n";
    assert_eq!(text(&check, &three()), expected);
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

/// One edit made to the kind-test base check.
type Edit = Box<dyn Fn(&mut Check)>;

fn changed(edit: impl FnOnce(&mut Check)) -> Vec<u8> {
    let mut check = test_base();
    edit(&mut check);
    definition_with_numbers(&check, &[])
}

const TEST_BASE: &str = "tensile-check-definition 2\nkind test\nrunner -\nlevel -\nrun 2 5:cargo 4:test\n\
cover repository\nstarts -\nalso 0\nenv 0\n";

#[test]
fn every_part_present_is_the_whole_literal() {
    let mut check = test_base();
    check.kind = Kind::Command;
    check.runner = Some("junit".to_string());
    check.level = Some("unit".to_string());
    check.run = words(&["make", "check", "DIR=src"]);
    check.cover = Cover::Paths(words(&["src", "lib", "src"]));
    check.starts = Some("scripts/t.sh".to_string());
    check.also = words(&["tests/fx", "data"]);
    check.env = env(&[("RUST_LOG", "debug"), ("CI", "1")]);
    let expected = "tensile-check-definition 2\nkind command\nrunner 5:junit\nlevel 4:unit\n\
run 3 4:make 5:check 7:DIR=src\ncover paths 2 3:lib 3:src\nstarts 12:scripts/t.sh\n\
also 2 4:data 8:tests/fx\nenv 2 2:CI 1:1 8:RUST_LOG 5:debug\n";
    assert_eq!(String::from_utf8(definition_with_numbers(&check, &[])).unwrap(), expected);
}

#[test]
fn each_package_cover_and_empty_run_has_its_line() {
    let cases: [(Edit, &str); 3] = [
        (Box::new(|c| c.cover = Cover::Package(Some("tn".to_string()))), "\ncover package 2:tn\n"),
        (Box::new(|c| c.cover = Cover::Package(None)), "\ncover package -\n"),
        (Box::new(|c| c.run = Vec::new()), "\nrun 0\n"),
    ];
    for (edit, line) in cases {
        let text = String::from_utf8(changed(edit)).unwrap();
        assert!(text.contains(line), "{line:?} missing from {text:?}");
    }
}

#[test]
fn each_part_in_the_definition_changes_the_bytes() {
    let edits: Vec<(&str, Edit)> = vec![
        ("one command word", Box::new(|c| c.run = words(&["cargo", "build"]))),
        ("runner", Box::new(|c| c.runner = Some("tap".to_string()))),
        ("kind", Box::new(|c| c.kind = Kind::Command)),
        ("level", Box::new(|c| c.level = Some("integration".to_string()))),
        ("cover paths", Box::new(|c| c.cover = Cover::Paths(words(&["src"])))),
        ("cover package", Box::new(|c| c.cover = Cover::Package(None))),
        ("starts", Box::new(|c| c.starts = Some("run.sh".to_string()))),
        ("also", Box::new(|c| c.also = words(&["fixtures"]))),
        ("env key added", Box::new(|c| c.env = env(&[("CI", "1")]))),
    ];
    for (part, edit) in edits {
        assert_ne!(changed(edit), TEST_BASE.as_bytes(), "{part} did not change the definition");
    }
}

#[test]
fn package_named_and_unnamed_differ_and_paths_differ_from_package() {
    let named = changed(|c| c.cover = Cover::Package(Some("tn".to_string())));
    let unnamed = changed(|c| c.cover = Cover::Package(None));
    let paths = changed(|c| c.cover = Cover::Paths(words(&["tn"])));
    assert_ne!(named, unnamed);
    assert_ne!(named, paths);
}

#[test]
fn a_cover_path_added_changes_the_bytes() {
    let one = changed(|c| c.cover = Cover::Paths(words(&["src"])));
    let two = changed(|c| c.cover = Cover::Paths(words(&["src", "tests"])));
    assert_ne!(one, two);
}

#[test]
fn an_env_value_changed_changes_the_bytes() {
    let one = changed(|c| c.env = env(&[("CI", "1")]));
    let other = changed(|c| c.env = env(&[("CI", "0")]));
    assert_ne!(one, other);
}

#[test]
fn order_and_duplicates_of_paths_and_also_do_not_count() {
    let orders = [
        words(&["b", "a", "c"]),
        words(&["c", "b", "a"]),
        words(&["a", "c", "b", "a"]),
        words(&["c", "c", "a", "b", "b"]),
    ];
    let cover_expected = changed(|c| c.cover = Cover::Paths(words(&["a", "b", "c"])));
    let also_expected = changed(|c| c.also = words(&["a", "b", "c"]));
    for order in orders {
        let cover_order = order.clone();
        assert_eq!(changed(|c| c.cover = Cover::Paths(cover_order)), cover_expected, "cover {order:?}");
        let also_order = order.clone();
        assert_eq!(changed(|c| c.also = also_order), also_expected, "also {order:?}");
    }
}

#[test]
fn env_inserted_in_another_order_is_equal() {
    let mut forward = BTreeMap::new();
    forward.insert("A".to_string(), "1".to_string());
    forward.insert("B".to_string(), "2".to_string());
    let mut backward = BTreeMap::new();
    backward.insert("B".to_string(), "2".to_string());
    backward.insert("A".to_string(), "1".to_string());
    assert_eq!(changed(|c| c.env = forward), changed(|c| c.env = backward));
}

#[test]
fn fields_outside_the_definition_do_not_change_the_bytes() {
    let edits: Vec<(&str, Edit)> = vec![
        ("id", Box::new(|c| c.id = "other".to_string())),
        ("file", Box::new(|c| c.file = "sub/tensile.toml".to_string())),
        ("line", Box::new(|c| c.line = 40)),
        ("col", Box::new(|c| c.col = 7)),
        ("tools", Box::new(|c| c.tools = words(&["cargo"]))),
        ("limit_secs", Box::new(|c| c.limit_secs = Some(60))),
        ("results", Box::new(|c| c.results = Some("out.xml".to_string()))),
        ("broken_when", Box::new(|c| c.broken_when = words(&["linker error"]))),
        ("ignore", Box::new(|c| c.ignore = words(&["Cargo.lock"]))),
        ("outside", Box::new(|c| c.outside = words(&["/usr/lib"]))),
        ("platforms", Box::new(|c| c.platforms = words(&["macos"]))),
        ("fresh", Box::new(|c| c.fresh = Some(true))),
        ("parallel", Box::new(|c| c.parallel = true)),
        ("signed", Box::new(|c| c.signed = true)),
    ];
    for (field, edit) in edits {
        assert_eq!(changed(edit), TEST_BASE.as_bytes(), "{field} changed the definition");
    }
}

#[test]
fn a_word_with_a_space_or_newline_cannot_read_as_two_words() {
    let one_word = String::from_utf8(changed(|c| c.run = words(&["a b"]))).unwrap();
    let two_words = String::from_utf8(changed(|c| c.run = words(&["a", "b"]))).unwrap();
    assert!(one_word.contains("\nrun 1 3:a b\n"), "{one_word:?}");
    assert!(two_words.contains("\nrun 2 1:a 1:b\n"), "{two_words:?}");
    assert_ne!(one_word, two_words);
    let newline = changed(|c| c.run = words(&["a\nb"]));
    assert_ne!(newline, two_words.as_bytes());
}
