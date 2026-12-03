use crate::receipt::Verdict::{Failed, Proven};

use super::{counts_for_check, fixture_key, fixture_stored as at, CheckRules};

#[test]
fn counts_for_check_applies_the_key_and_named_platforms() {
    let mut other_key = at("a2", "linux", 20, Failed);
    other_key.receipt.code.before = "other".into();
    let rows = [
        ("no platforms named", at("a1", "linux", 10, Proven), vec![], true),
        ("named platform", at("a1", "linux", 10, Proven), vec!["linux"], true),
        ("unnamed platform", at("a2", "macos", 20, Failed), vec!["linux"], false),
        ("other key", other_key, vec!["linux"], false),
    ];
    for (name, stored, platforms, expected) in rows {
        let rules = CheckRules { platforms: platforms.into_iter().map(String::from).collect(), fresh: false, flaky_ok: false };
        assert_eq!(counts_for_check(&stored, &fixture_key(), &rules), expected, "{name}");
    }
}
