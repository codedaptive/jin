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
