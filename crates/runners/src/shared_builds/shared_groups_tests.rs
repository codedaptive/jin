use std::path::Path;

use checks::{Check, Cover, Kind};

use super::shared_groups::shared_groups;

fn check(id: &str, command: &str) -> Check {
    let run = command.split_whitespace().map(String::from).collect();
    let mut check = Check::new(id.into(), "jin.toml".into(), run, Kind::Test, Cover::Repository);
    check.runner = Some("cargo".into());
    check
}

#[test]
fn groups_only_matching_builds_in_input_order_with_shortest_limits() {
    let root = Path::new("repo");
    for (left, right, count) in [
        ("-p a", "-p b", 1), ("--lib", "--test x", 1), ("-- foo", "-- bar", 1),
        ("-pa", "", 0), ("", "--release", 0), ("", "--features x", 0), ("", "--target t", 0),
        ("--manifest-path a", "--manifest-path b", 0), ("", "--config k=v", 0),
    ] {
        let pair = [check("a", &format!("cargo test {left}")), check("b", &format!("cargo test {right}"))];
        assert_eq!(shared_groups(&pair, root).len(), count, "{left}, {right}");
    }
    let a = check("a", "cargo test");
    let b = check("b", "cargo test");
    assert!(shared_groups(std::slice::from_ref(&a), root).is_empty());
    for other in [
        Check { parallel: true, ..b.clone() },
        Check { file: "x/jin.toml".into(), ..b.clone() },
        Check { env: [("X".into(), "1".into())].into(), ..b.clone() },
        Check { kind: Kind::Command, ..b.clone() },
        Check { runner: Some("other".into()), ..b.clone() },
        check("b", "cargo +nightly test"),
        check("b", "cargo nextest run"),
    ] {
        assert!(shared_groups(&[a.clone(), other.clone()], root).is_empty(), "{other:?}");
    }
    let mut checks = vec![
        Check { idle_secs: 10, limit_secs: Some(80), ..check("z", "cargo test -pz --lib") },
        a,
        Check { idle_secs: 5, limit_secs: None, ..check("c", "cargo test -pc --test x") },
    ];
    let groups = shared_groups(&checks, root);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].ids, ["z", "c"]);
    assert_eq!(groups[0].words, ["cargo", "test", "--no-run", "-p", "z", "-p", "c", "--lib", "--test", "x"]);
    assert_eq!((groups[0].idle_secs, groups[0].limit_secs), (5, Some(80)));
    checks.extend([b, Check { limit_secs: Some(30), ..check("d", "cargo test -pd") }]);
    let groups = shared_groups(&checks, root);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].ids, ["z", "c", "d"]);
    assert_eq!(groups[0].limit_secs, Some(30));
    assert_eq!(groups[1].ids, ["a", "b"]);
    assert_eq!(groups[1].limit_secs, None);
}
