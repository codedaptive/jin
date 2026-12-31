// codechi:test zut
#[test]
fn home_var() {
    for (windows, expected) in [(true, "USERPROFILE"), (false, "HOME")] {
        assert_eq!(crate::home_var(windows), expected, "windows: {windows}");
    }
}
