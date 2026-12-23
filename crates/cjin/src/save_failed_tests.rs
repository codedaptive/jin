// codechi:test zut
use super::save_failed;

#[test]
fn recognizes_a_not_kept_line_with_or_without_a_leading_exit_tag() {
    for (error, failed) in [
        ("4:store not ready, results not kept: x", true),
        ("cjin was told to stop\nstore not ready, results not kept: x", true),
        ("4:store not ready, results not kept: x\ntool fault: git; slower path: p", true),
        ("store not ready, nothing run: x", false),
        ("detail: store not ready, results not kept: x", false),
    ] {
        assert_eq!(save_failed(error), failed, "{error}");
    }
}
