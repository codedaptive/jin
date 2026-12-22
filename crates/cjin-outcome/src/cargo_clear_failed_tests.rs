// codechi:test zut
use super::cargo_clear_failed;

#[test]
fn cargo_clear_failed_rows() {
    for (output, expected) in [
        ("test a ... FAILED\nprintok", false),
        ("test a ... FAILED\n\nfailures:\n\n---- a stdout ----\nprintok", true),
    ] {
        assert_eq!(cargo_clear_failed(output, &["a"]), [expected], "{output}");
    }
}
