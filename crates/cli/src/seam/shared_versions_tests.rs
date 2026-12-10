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

#[test]
fn shared_versions_asks_once_per_way_of_asking() {
    let pytest =
        Check { runner: Some("pytest".into()), run: vec!["pytest".into(), "-k".into(), "a".into()], ..check() };
    let go = Check { runner: Some("go".into()), run: vec!["go".into(), "test".into(), "./a".into()], ..check() };
    let command = Check { kind: Kind::Command, run: vec!["make".into(), "a".into()], ..check() };
    let vitest = Check { runner: Some("vitest".into()), ..check() };
    let run = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<String>>();
    let with = |base: &Check, words: &[&str]| Check { run: run(words), ..base.clone() };
    let rows: Vec<(&str, Check, Check, usize)> = vec![
        ("the same check", check(), check(), 1),
        (
            "another id, level and cover",
            check(),
            Check { id: "other".into(), level: Some("fast".into()), cover: Cover::Repository, ..check() },
            1,
        ),
        ("another check file in the same folder", check(), Check { file: "sub/more.toml".into(), ..check() }, 1),
        ("another kind", check(), Check { kind: Kind::Command, ..check() }, 2),
        ("another runner", check(), Check { runner: Some("pytest".into()), ..check() }, 2),
        (
            "cargo arguments",
            check(),
            Check { run: vec!["cargo".into(), "test".into(), "-p".into(), "a".into()], ..check() },
            1,
        ),
        (
            "rustup selector",
            check(),
            Check { run: vec!["cargo".into(), "+nightly".into(), "test".into()], ..check() },
            2,
        ),
        ("another program", check(), Check { run: vec!["/opt/cargo".into(), "test".into()], ..check() }, 2),
        ("bare plus", check(), Check { run: vec!["cargo".into(), "+".into(), "test".into()], ..check() }, 1),
        (
            "python -m pytest arguments",
            Check {
                run: vec!["/v/bin/python".into(), "-m".into(), "pytest".into(), "a.py".into(), "-v".into()],
                ..pytest.clone()
            },
            Check {
                run: vec!["/v/bin/python".into(), "-m".into(), "pytest".into(), "b.py".into(), "-v".into()],
                ..pytest.clone()
            },
            1,
        ),
        (
            "python -m poetry run pytest against python -m pytest",
            with(&pytest, &["python", "-m", "poetry", "run", "pytest", "a.py"]),
            with(&pytest, &["python", "-m", "pytest", "a.py"]),
            2,
        ),
        (
            "node vitest script paths",
            with(&vitest, &["node", "a/node_modules/.bin/vitest", "run"]),
            with(&vitest, &["node", "b/node_modules/.bin/vitest", "run"]),
            2,
        ),
        (
            "node vitest arguments",
            with(&vitest, &["node", "node_modules/.bin/vitest", "run", "x.test.ts"]),
            with(&vitest, &["node", "node_modules/.bin/vitest", "run", "y.test.ts"]),
            1,
        ),
        (
            "node vitest script against another node script",
            with(&vitest, &["node", "node_modules/.bin/vitest", "run"]),
            with(&vitest, &["node", "scripts/test.js", "run"]),
            2,
        ),
        (
            "npx vitest arguments",
            with(&vitest, &["npx", "vitest", "run", "a"]),
            with(&vitest, &["npx", "vitest", "run", "b"]),
            1,
        ),
        ("pytest arguments", pytest.clone(), with(&pytest, &["pytest", "-k", "b"]), 1),
        (
            "poetry run pytest arguments",
            with(&pytest, &["poetry", "run", "pytest", "-x"]),
            with(&pytest, &["poetry", "run", "pytest", "-k", "b"]),
            1,
        ),
        (
            "env pytest with another variable",
            with(&pytest, &["env", "CI=1", "pytest"]),
            with(&pytest, &["env", "CI=2", "pytest"]),
            2,
        ),
        ("make pytest targets", with(&pytest, &["make", "pytest", "a"]), with(&pytest, &["make", "pytest", "b"]), 1),
        ("python scripts under pytest", with(&pytest, &["python3", "a.py"]), with(&pytest, &["python3", "b.py"]), 1),
        (
            "rustup selector on a command",
            with(&command, &["cargo", "+nightly", "test"]),
            with(&command, &["cargo", "test"]),
            1,
        ),
        ("plus word after a program other than cargo", with(&check(), &["sh", "+nightly"]), with(&check(), &["sh"]), 1),
        ("go arguments", go.clone(), Check { run: vec!["go".into(), "test".into(), "./b".into()], ..go }, 1),
        ("command arguments", command.clone(), with(&command, &["make", "b"]), 1),
        ("a check file in another folder", check(), Check { file: "other/jin.toml".into(), ..check() }, 2),
        ("another env", check(), Check { env: BTreeMap::from([("A".to_string(), "2".to_string())]), ..check() }, 2),
        ("other tools", check(), Check { tools: vec!["rustc".into(), "go".into()], ..check() }, 2),
    ];
    for (name, first, second, expected_asks) in rows {
        let asks = Cell::new(0);
        let versions = |_: &Check| {
            asks.set(asks.get() + 1);
            BTreeMap::from([("answer".to_string(), asks.get().to_string())])
        };
        let shared = shared_versions(&versions);
        assert_eq!(shared(&first), BTreeMap::from([("answer".into(), "1".into())]), "{name}: first answer");
        let second_answer = shared(&second);
        assert_eq!(asks.get(), expected_asks, "{name}: times the versions were asked");
        assert_eq!(
            second_answer,
            BTreeMap::from([("answer".into(), expected_asks.to_string())]),
            "{name}: second answer"
        );
    }
}
