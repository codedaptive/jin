use super::run_token_name;

#[test]
fn formats_the_pid_and_padded_lowercase_hex() {
    for (pid, random, expected) in [
        (42, 0xab12, "42-run-token-0000000000000000000000000000ab12"),
        (u32::MAX, 0, "4294967295-run-token-00000000000000000000000000000000"),
        (1, u128::MAX, "1-run-token-ffffffffffffffffffffffffffffffff"),
    ] {
        assert_eq!(run_token_name(pid, random), expected, "{pid} {random}");
    }
}
