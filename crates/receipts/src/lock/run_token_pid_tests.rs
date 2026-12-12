use super::{run_token_name, run_token_pid};

#[test]
fn reads_only_run_token_names() {
    for (name, expected) in [
        (run_token_name(42, 0xab12), Some(42)),
        (run_token_name(u32::MAX, u128::MAX), Some(u32::MAX)),
        ("42-run-token-A".into(), Some(42)),
        ("42-ab12".into(), None),
        ("x-run-token-ab".into(), None),
        ("42-run-token-".into(), None),
        ("42-run-token-zz".into(), None),
    ] {
        assert_eq!(run_token_pid(&name), expected, "{name}");
    }
}
