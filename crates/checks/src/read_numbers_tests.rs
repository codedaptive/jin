use toml::de::DeTable;

use crate::read_numbers::read_numbers;
use crate::value_error::ValueError;
use crate::{Kind, MeasureNumber};

fn number(name: &str, min: Option<f64>, max: Option<f64>) -> MeasureNumber {
    MeasureNumber { name: name.to_string(), min, max }
}

fn error(at: usize, what: &str, fix: &str) -> ValueError {
    ValueError { at, what: what.to_string(), fix: fix.to_string() }
}

/// Where the tests say the `kind` value is.
const KIND_AT: usize = 99;
const NONE: &str = "add numbers = { <name> = {} }, with min or max for a limit";
const NAME: &str = "name it with no spaces and no `=`, as the run prints name=value unit";

#[test]
fn read_numbers_reads_each_name_and_limit_and_reports_each_problem() {
    let cases: Vec<(&str, Kind, Vec<MeasureNumber>, Vec<ValueError>)> = vec![
        (
            "numbers = { qps = { min = 900.5 }, p50_ms = { min = 1, max = 40 }, rows = {} }",
            Kind::Measure,
            vec![number("qps", Some(900.5), None), number("p50_ms", Some(1.0), Some(40.0)), number("rows", None, None)],
            vec![],
        ),
        ("", Kind::Test, vec![], vec![]),
        (
            "numbers = { a = {} }",
            Kind::Test,
            vec![],
            vec![error(0, "`numbers` is only for a measure", "remove it, or set kind = \"measure\"")],
        ),
        ("", Kind::Measure, vec![], vec![error(KIND_AT, "a measure names no numbers", NONE)]),
        ("numbers = {}", Kind::Measure, vec![], vec![error(KIND_AT, "a measure names no numbers", NONE)]),
        (
            "numbers = [\"a\"]",
            Kind::Measure,
            vec![],
            vec![error(10, "`numbers` is not a table of names", "write numbers = { <name> = {} }")],
        ),
        (
            "numbers = { \"p50 ms\" = {}, \"a=b\" = {}, \"\" = {} }",
            Kind::Measure,
            vec![],
            vec![
                error(12, "`p50 ms` cannot be a number's name", NAME),
                error(27, "`a=b` cannot be a number's name", NAME),
                error(39, "`` cannot be a number's name", NAME),
            ],
        ),
        (
            "numbers = { a = 40 }",
            Kind::Measure,
            vec![],
            vec![error(16, "the limits of `a` are not a table", "write a = { min = ..., max = ... }, or a = {}")],
        ),
        (
            "numbers = { a = { most = 1 } }",
            Kind::Measure,
            vec![],
            vec![error(18, "unknown field `most`", "remove it, or use one of: min, max")],
        ),
        (
            "numbers = { a = { min = \"1\", max = inf } }",
            Kind::Measure,
            vec![],
            vec![
                error(24, "the min of `a` is not a number", "write min = 40 or min = 0.5, a finite number"),
                error(35, "the max of `a` is not a number", "write max = 40 or max = 0.5, a finite number"),
            ],
        ),
        (
            "numbers = { a = { min = 5, max = 4.5 } }",
            Kind::Measure,
            vec![],
            vec![error(24, "the min of `a` is above its max", "make min at most max")],
        ),
    ];
    for (text, kind, numbers, errors) in cases {
        let doc = DeTable::parse(text).unwrap();
        let mut found = Vec::new();
        let got = read_numbers(doc.get_ref(), kind, KIND_AT, &mut found);
        assert_eq!((got, found), (numbers, errors), "{text} {kind:?}");
    }
}
