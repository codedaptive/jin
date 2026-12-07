use std::cell::Cell;
use std::collections::BTreeMap;

use checks::{Check, Cover, Kind};

use super::shared_versions::shared_versions;

fn check() -> Check {
    Check {
        runner: Some("cargo".into()),
        env: BTreeMap::from([("A".to_string(), "1".to_string())]),
        tools: vec!["rustc".into()],
        ..Check::new(
            "unit".into(),
            "sub/jin.toml".into(),
            vec!["cargo".into(), "test".into()],
            Kind::Test,
            Cover::Paths(vec!["src".into()]),
        )
    }
}

/// What the given versions say of a check: its run words and declared tools, so checks asked differently can get
/// different answers.
fn answer(check: &Check) -> BTreeMap<String, String> {
    BTreeMap::from([("run".to_string(), check.run.join(" ")), ("tools".to_string(), check.tools.join(" "))])
}

#[test]
fn shared_versions_asks_once_per_way_of_asking() {
    // A case: its name, the check asked after `check()`, how many times the given versions are asked for the two.
    let rows: Vec<(&str, Check, usize)> = vec![
        ("the same check", check(), 1),
        (
            "another id, level and cover",
            Check { id: "other".into(), level: Some("fast".into()), cover: Cover::Repository, ..check() },
            1,
        ),
        ("another check file in the same folder", Check { file: "sub/more.toml".into(), ..check() }, 1),
        ("another kind", Check { kind: Kind::Command, ..check() }, 2),
        ("another runner", Check { runner: Some("pytest".into()), ..check() }, 2),
        ("another run", Check { run: vec!["cargo".into(), "+nightly".into(), "test".into()], ..check() }, 2),
        ("a check file in another folder", Check { file: "other/jin.toml".into(), ..check() }, 2),
        ("another env", Check { env: BTreeMap::from([("A".to_string(), "2".to_string())]), ..check() }, 2),
        ("other tools", Check { tools: vec!["rustc".into(), "go".into()], ..check() }, 2),
    ];
    for (name, second, expected_asks) in rows {
        let asks = Cell::new(0);
        let versions = |check: &Check| {
            asks.set(asks.get() + 1);
            answer(check)
        };
        let shared = shared_versions(&versions);
        assert_eq!(shared(&check()), answer(&check()), "{name}: the first check's answer");
        assert_eq!(shared(&second), answer(&second), "{name}: the second check's answer");
        assert_eq!(asks.get(), expected_asks, "{name}: times the versions were asked");
    }
}
