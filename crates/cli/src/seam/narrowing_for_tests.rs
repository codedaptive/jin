use std::cell::Cell;
use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};
use receipts::{Here, Narrowing};

use super::narrowing_for::narrowing_for;

pub(super) fn check(id: &str) -> Check {
    Check {
        id: id.into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Test,
        runner: None,
        cover: Cover::Paths(vec!["src".into()]),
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

pub(super) fn tools(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(tool, version)| ((*tool).into(), (*version).into())).collect()
}

/// A case: its name, `--here`, `--max-age`, the narrowing expected, how many times versions are asked.
type Row<'a> = (&'a str, bool, Option<u64>, Narrowing, usize);

#[test]
fn narrowing_for_takes_the_checks_own_tools_under_here() {
    let asked = Cell::new(0);
    let versions = |_: &Check| {
        asked.set(asked.get() + 1);
        tools(&[("cargo", "1.80"), ("rustc", "1.80")])
    };
    let rows: Vec<Row> = vec![
        (
            "no --here: no tools asked",
            false,
            Some(3_600_000),
            Narrowing {
                here: None,
                max_age_ms: Some(3_600_000),
                now_ms: 42,
                require_signature: true,
                ..Default::default()
            },
            0,
        ),
        (
            "--here: this platform and the check's tools",
            true,
            None,
            Narrowing {
                here: Some(Here {
                    platform: receipts::current_platform(),
                    tools: tools(&[("cargo", "1.80"), ("rustc", "1.80")]),
                }),
                max_age_ms: None,
                now_ms: 42,
                require_signature: true,
                ..Default::default()
            },
            1,
        ),
    ];
    for (name, here, max_age_ms, expected, times) in rows {
        asked.set(0);
        assert_eq!(narrowing_for(&check("a"), &versions, here, max_age_ms, 42), expected, "{name}");
        assert_eq!(asked.get(), times, "{name}: versions asked");
    }
}
