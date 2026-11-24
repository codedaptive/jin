use checks::Check;
use receipts::{Here, Narrowing};

use super::narrowing_for_tests::{check, tools};
use super::narrowings_by_here::narrowings_by_here;

// Every field is set today; the base keeps this literal building when receipts adds a field.
#[allow(clippy::needless_update)]
fn here_with(pairs: &[(&str, &str)]) -> Narrowing {
    Narrowing {
        here: Some(Here { platform: receipts::current_platform(), tools: tools(pairs) }),
        max_age_ms: Some(60_000),
        now_ms: 7,
        ..Default::default()
    }
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).into()).collect()
}

/// A case: its name, the checks' ids, the groups expected.
type Row<'a> = (&'a str, Vec<&'a str>, Vec<(Narrowing, Vec<String>)>);

#[test]
fn narrowings_by_here_asks_each_check_under_its_own_tools() {
    // `a` and `c` use cargo 1.80; `b` uses cargo 1.79 and swift.
    let versions = |c: &Check| match c.id.as_str() {
        "b" => tools(&[("cargo", "1.79"), ("swift", "6.0")]),
        _ => tools(&[("cargo", "1.80")]),
    };
    let rows: Vec<Row> = vec![
        (
            "two checks on two versions of one tool: two narrowings, each with its own version",
            vec!["a", "b"],
            vec![
                (here_with(&[("cargo", "1.80")]), ids(&["a"])),
                (here_with(&[("cargo", "1.79"), ("swift", "6.0")]), ids(&["b"])),
            ],
        ),
        (
            "checks on the same versions share one narrowing, in the order first met",
            vec!["b", "a", "c"],
            vec![
                (here_with(&[("cargo", "1.79"), ("swift", "6.0")]), ids(&["b"])),
                (here_with(&[("cargo", "1.80")]), ids(&["a", "c"])),
            ],
        ),
        ("no checks: no narrowing", Vec::new(), Vec::new()),
    ];
    for (name, names, expected) in rows {
        let checks: Vec<Check> = names.iter().map(|id| check(id)).collect();
        assert_eq!(narrowings_by_here(&checks, &versions, Some(60_000), 7), expected, "{name}");
    }
}
