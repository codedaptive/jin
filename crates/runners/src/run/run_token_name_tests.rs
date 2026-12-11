use super::run_token_name::run_token_name;

#[test]
fn run_token_name_rows() {
    let rows: [(u32, u128, &str); 3] = [
        (42, 0, "42-run-token-00000000000000000000000000000000"),
        (7, u128::MAX, "7-run-token-ffffffffffffffffffffffffffffffff"),
        (1, 0xabc, "1-run-token-00000000000000000000000000000abc"),
    ];
    for (pid, random, expected) in rows {
        assert_eq!(run_token_name(pid, random), expected, "pid {pid}, random {random}");
    }
}
