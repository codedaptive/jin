use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

use super::select_checks;

fn check(id: &str, file: &str, level: Option<&str>) -> Check {
    Check {
        id: id.into(),
        file: file.into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Test,
        runner: None,
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: level.map(String::from),
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

/// A row: its name, the selectors, the level and the ids expected.
type Row<'a> = (&'a str, &'a [&'a str], Option<&'a str>, &'a [&'a str]);

#[test]
fn select_checks_keeps_the_named_checks_in_order() {
    let checks = [
        check("unit", "tensile.toml", Some("unit")),
        check("api", "crates/api/tensile.toml", Some("integration")),
        check("core", "crates/core/tensile.toml", Some("unit")),
        check("other", "crates-x/tensile.toml", None),
    ];
    let rows: [Row; 12] = [
        ("nothing named", &[], None, &["unit", "api", "core", "other"]),
        ("an id", &["api"], None, &["api"]),
        ("a folder", &["crates"], None, &["api", "core"]),
        ("a folder with a slash", &["crates/"], None, &["api", "core"]),
        ("a check's own folder", &["crates/api"], None, &["api"]),
        ("the top as .", &["."], None, &["unit", "api", "core", "other"]),
        ("the top as empty", &[""], None, &["unit", "api", "core", "other"]),
        ("a level", &[], Some("unit"), &["unit", "core"]),
        ("a folder and a level", &["crates"], Some("unit"), &["core"]),
        ("two ids, kept in check order", &["core", "unit"], None, &["unit", "core"]),
        ("a name that is no id or folder", &["nope"], None, &[]),
        ("part of a folder name", &["crates/ap"], None, &[]),
    ];
    for (name, selectors, level, expected) in rows {
        let selectors: Vec<String> = selectors.iter().map(|s| s.to_string()).collect();
        let got: Vec<&str> = select_checks(&checks, &selectors, level).iter().map(|c| c.id.as_str()).collect();
        assert_eq!(got, expected, "{name}");
    }
}
