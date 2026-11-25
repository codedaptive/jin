use checks::{Check, Cover, Kind};
use serde_json::{json, Value};

use super::definition_json;
use super::fixture_check::check;

fn every_field() -> Check {
    let mut check = Check::new(
        "search-unit".into(),
        "search/tensile.toml".into(),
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
        "id": "unit", "file": "tensile.toml", "run": ["make", "test"], "kind": "command", "runner": null,
        "level": null, "cover": cover, "starts": null, "also": [], "outside": [], "ignore": [], "env": {},
        "tools": [], "limit_secs": null, "results": null, "broken_when": [], "platforms": [], "fresh": null,
        "parallel": false,
    })
}

#[test]
fn definition_json_holds_the_whole_definition() {
    let rows: Vec<(&str, Check, Value)> = vec![
        (
            "every field set",
            every_field(),
            json!({
                "id": "search-unit", "file": "search/tensile.toml", "run": ["pytest", "tests"], "kind": "test",
                "runner": "pytest", "level": "unit", "cover": ["search", "store/schema"], "starts": "search/run.sh",
                "also": ["fixtures/queries"], "outside": ["../data"], "ignore": ["Cargo.lock"],
                "env": { "SEARCH_BACKEND": "sqlite" }, "tools": ["docker"], "limit_secs": 600,
                "results": "out/itest.xml", "broken_when": ["database is locked"],
                "platforms": ["macos-arm64", "linux-x86_64"], "fresh": true, "parallel": true,
            }),
        ),
        ("every optional field empty", check(), empty_fields(json!("repository"))),
        (
            "a named package",
            Check { cover: Cover::Package(Some("store".into())), ..check() },
            empty_fields(json!({ "package": "store" })),
        ),
        ("a package not named", Check { cover: Cover::Package(None), ..check() }, empty_fields(json!({ "package": null }))),
    ];
    for (name, given, expected) in rows {
        assert_eq!(definition_json(&given), expected, "{name}");
    }
}
