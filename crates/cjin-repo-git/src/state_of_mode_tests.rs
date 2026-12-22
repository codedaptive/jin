// codechi:test zut
#[test]
fn state_of_mode() {
    for (mode, state) in [
        ("100755", "f42+x"), ("120000", "f42@"), ("160000", "f42/"),
        ("100644", "f42"), ("other", "f42"),
    ] {
        assert_eq!(crate::state_of_mode(mode, "f42"), state, "{mode}");
    }
}
