use checks::{read_checks, CheckFile};

use super::{check_rules_of, CheckRules};

const MAC: &str = "macos-arm64";
const LINUX: &str = "linux-x86_64";
const HEAD: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";

#[test]
fn check_rules_of_copies_platforms_and_flaky_ok_and_defaults_fresh_by_kind() {
    let rows = [
        ("nothing declared", "", &[][..], false, false),
        ("two platforms", "platforms = [\"macos-arm64\", \"linux-x86_64\"]\n", &[MAC, LINUX][..], false, false),
        ("fresh declared", "fresh = true\n", &[][..], true, false),
        ("a measure is fresh by default", "kind = \"measure\"\nnumbers = { wall = { max = 10 } }\n", &[][..], true, false),
        ("flaky_ok declared", "flaky_ok = true\n", &[][..], false, true),
    ];
    for (name, extra, platforms, fresh, flaky_ok) in rows {
        let read = read_checks(&[CheckFile { path: "jin.toml".into(), text: format!("{HEAD}{extra}") }], &|_| true);
        assert!(read.problems.is_empty(), "{name}: {:?}", read.problems);
        let expected = CheckRules { platforms: platforms.iter().map(|p| (*p).into()).collect(), fresh, flaky_ok };
        assert_eq!(check_rules_of(&read.checks[0]), expected, "{name}");
    }
}
