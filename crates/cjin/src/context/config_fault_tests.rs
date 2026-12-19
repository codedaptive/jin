use super::config_fault;

#[test]
fn preserves_complete_faults_and_tags_parse_errors() {
    for (input, expected) in [
        ("4:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it\ntool fault: old-config; slower path: git mv jin.toml jin1.toml, then cjin init and cjin init --undeclared",
         "4:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it\ntool fault: old-config; slower path: git mv jin.toml jin1.toml, then cjin init and cjin init --undeclared"),
        ("jin.toml: invalid", "4:jin.toml: invalid\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
    ] {
        assert_eq!(config_fault(input.into()), expected, "{input}");
    }
}
