use checks::{read_checks, Check, CheckFile, CheckIndex, Cover, Kind};
use serde_json::{json, Value};

use super::definition_json;
use super::fixture_check::check;

fn every_field() -> Check {
    let mut check = Check::new(
        "search-unit".into(),
        "search/jin.toml".into(),
        vec!["pytest".into(), "tests".into()],
        Kind::Test,
        Cover::Paths(vec!["search".into(), "store/schema".into()]),
    );
    check.line = 7;
    check.col = 8;
    check.runner = Some("pytest".into());
    check.starts = Some("search/run.sh".into());
    check.also = vec!["fixtures/queries".into()];
    check.outside = vec!["../data".into()];
    check.ignore = vec!["Cargo.lock".into()];
    check.env = [("SEARCH_BACKEND".to_string(), "sqlite".to_string())].into_iter().collect();
    check.tools = vec!["docker".into()];
    check.level = Some("unit".into());
    check.limit_secs = Some(600);
    check.results = Some("out/itest.xml".into());
    check.broken_when = vec!["database is locked".into()];
    check.platforms = vec!["macos-arm64".into(), "linux-x86_64".into()];
    check.fresh = Some(true);
    check.parallel = true;
    check
}

/// The definition of `fixture_check::check()` written out, with `cover` as given.
fn empty_fields(cover: Value) -> Value {
    json!({
        "id": "unit", "file": "jin.toml", "run": ["make", "test"], "kind": "command", "runner": null,
        "level": null, "cover": cover, "starts": null, "also": [], "outside": [], "ignore": [], "env": {},
        "tools": [], "limit_secs": null, "results": null, "broken_when": [], "platforms": [], "fresh": null,
        "parallel": false, "numbers": [],
    })
}

/// A measure naming three numbers out of name order: `speed` with a max only, `latency` with both limits, and
/// `errors` with a min of -0.0.
const MEASURE_FILE: &str = "[[check]]\nid = \"unit\"\nrun = [\"bench.sh\"]\nkind = \"measure\"\nnumbers = { speed = { max \
                            = 10 }, latency = { min = 1.5, max = 20 }, errors = { min = -0.0 } }\n";

fn measure_files() -> Vec<CheckFile> {
    vec![CheckFile { path: "jin.toml".into(), text: MEASURE_FILE.into() }]
}

fn measure() -> Check {
    read_checks(&measure_files(), &|_| false).checks.into_iter().next().expect("the measure reads")
}

/// The definition of `measure()` written out, with `numbers` as given; a measure is always fresh.
fn measure_fields(numbers: Value) -> Value {
    json!({
        "id": "unit", "file": "jin.toml", "run": ["bench.sh"], "kind": "measure", "runner": null,
        "level": null, "cover": "repository", "starts": null, "also": [], "outside": [], "ignore": [], "env": {},
        "tools": [], "limit_secs": null, "results": null, "broken_when": [], "platforms": [], "fresh": true,
        "parallel": false, "numbers": numbers,
    })
}

#[test]
fn definition_json_holds_the_whole_definition() {
    let files = measure_files();
    let rows: Vec<(&str, Check, &[CheckFile], Value)> = vec![
        (
            "every field set",
            every_field(),
            &[],
            json!({
                "id": "search-unit", "file": "search/jin.toml", "run": ["pytest", "tests"], "kind": "test",
                "runner": "pytest", "level": "unit", "cover": ["search", "store/schema"], "starts": "search/run.sh",
                "also": ["fixtures/queries"], "outside": ["../data"], "ignore": ["Cargo.lock"],
                "env": { "SEARCH_BACKEND": "sqlite" }, "tools": ["docker"], "limit_secs": 600,
                "results": "out/itest.xml", "broken_when": ["database is locked"],
                "platforms": ["macos-arm64", "linux-x86_64"], "fresh": true, "parallel": true, "numbers": [],
            }),
        ),
        ("every optional field empty", check(), &[], empty_fields(json!("repository"))),
        (
            "a named package",
            Check { cover: Cover::Package(Some("store".into())), ..check() },
            &[],
            empty_fields(json!({ "package": "store" })),
        ),
        (
            "a package not named",
            Check { cover: Cover::Package(None), ..check() },
            &[],
            empty_fields(json!({ "package": null })),
        ),
        (
            "a measure: its numbers in file order, a -0.0 limit stored as 0.0",
            measure(),
            &files,
            measure_fields(json!([
                { "name": "speed", "min": null, "max": 10.0 },
                { "name": "latency", "min": 1.5, "max": 20.0 },
                { "name": "errors", "min": 0.0, "max": null },
            ])),
        ),
        ("a measure given no check files", measure(), &[], measure_fields(json!([]))),
    ];
    for (name, given, files, expected) in rows {
        // Compared as text too: a JSON value holding -0.0 equals one holding 0.0, but prints `-0.0`.
        let got = definition_json(&given, &CheckIndex::new(files));
        assert_eq!(got.to_string(), expected.to_string(), "{name}");
        assert_eq!(got, expected, "{name}");
    }
}
