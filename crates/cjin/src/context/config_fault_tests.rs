use super::config_fault;

#[test]
fn keeps_migration_steps_only_for_jin_one() {
    for (input, expected) in [
        ("3:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it",
         "4:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it\ntool fault: old-config; slower path: git mv jin.toml jin1.toml, then cjin init and cjin init --undeclared"),
        ("jin.toml: invalid", "4:jin.toml: invalid\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
    ] {
        assert_eq!(config_fault(input.into()), expected, "{input}");
    }
}
