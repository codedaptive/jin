use super::config_fault;

#[test]
fn passes_a_formed_fault_through() {
    for (input, expected) in [
        ("4:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it\ntool fault: old-config; slower path: git mv jin.toml jin1.toml, then a jin.toml written as step 2 shows, then cjin init",
         "4:jin.toml is in Jin 1's form ([[check]] tables)\n1. Keep it\ntool fault: old-config; slower path: git mv jin.toml jin1.toml, then a jin.toml written as step 2 shows, then cjin init"),
        ("jin.toml: invalid", "4:jin.toml: invalid\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
        ("jin.toml: [limits] test: takes a time above zero such as 150s, 10m or 1h30m, not 0s.",
         "4:jin.toml: [limits] test: takes a time above zero such as 150s, 10m or 1h30m, not 0s.\ntool fault: bad-config; slower path: that line fixed, then the same command"),
    ] {
        assert_eq!(config_fault(input.into()), expected, "{input}");
    }
}
