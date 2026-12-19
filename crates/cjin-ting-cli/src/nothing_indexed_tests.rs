// codechi:test zut
#[test]
fn nothing_indexed() {
    for (stderr, expected) in [
        (r#"Error: nothing indexed under "crates/a""#, Some("crates/a")),
        (r#"nothing indexed under "src/x y" (run ccting init)"#, Some("src/x y")),
        ("Ting not initialized in /tmp", None),
        ("nothing indexed under crates/a", None),
    ] {
        assert_eq!(crate::nothing_indexed::nothing_indexed(stderr).as_deref(), expected, "{stderr}");
    }
}
