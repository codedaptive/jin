use checks::{Check, Cover, Kind};
use serde_json::{json, Value};

use super::definition_json;
use super::fixture_check::check;

fn every_field() -> Check {
    Check {
        id: "search-unit".into(),
        file: "search/tensile.toml".into(),
        line: 7,
        col: 8,
        run: vec!["pytest".into(), "tests".into()],
        kind: Kind::Test,
        runner: Some("pytest".into()),
        cover: Cover::Paths(vec!["search".into(), "store/schema".into()]),
        starts: Some("search/run.sh".into()),
        also: vec!["fixtures/queries".into()],
        outside: vec!["../data".into()],
        ignore: vec!["Cargo.lock".into()],
        env: [("SEARCH_BACKEND".to_string(), "sqlite".to_string())].into_iter().collect(),
        tools: vec!["docker".into()],
        level: Some("unit".into()),
        limit_secs: Some(600),
        results: Some("out/itest.xml".into()),
        broken_when: vec!["database is locked".into()],
        platforms: vec!["macos-arm64".into(), "linux-x86_64".into()],
        fresh: Some(true),
        parallel: true,
        signed: true,
    }
}

/// The definition of `fixture_check::check()` written out, with `cover` as given.
fn empty_fields(cover: Value) -> Value {
    json!({
        "id": "unit", "file": "tensile.toml", "run": ["make", "test"], "kind": "command", "runner": null,
        "level": null, "cover": cover, "starts": null, "also": [], "outside": [], "ignore": [], "env": {},
        "tools": [], "limit_secs": null, "results": null, "broken_when": [], "platforms": [], "fresh": null,
        "parallel": false, "signed": false,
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
                "platforms": ["macos-arm64", "linux-x86_64"], "fresh": true, "parallel": true, "signed": true,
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
