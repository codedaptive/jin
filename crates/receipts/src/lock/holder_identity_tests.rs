use super::holder_identity;

#[test]
fn reads_only_a_matching_three_field_identity() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("holder");
    assert_eq!(holder_identity(&path), None, "missing");
    let pid = std::process::id();
    let known = cfg!(any(target_os = "macos", target_os = "linux", windows));
    for (text, expected) in [
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        (format!("{pid} 17 {}", crate::process::process_started(pid).unwrap()), Some((pid, 17))),
        (format!("{pid} 18 -"), Some((pid, 18))),
        (format!("{pid} 19 18446744073709551615"), (!known).then_some((pid, 19))),
        (format!("{pid} 20"), None),
        (format!("{pid} 21 - extra"), None),
        ("garbage".into(), None),
        ("x 1 -".into(), None),
        (format!("{pid} x -"), None),
        (format!("{pid} 1 x"), None),
    ] {
        std::fs::write(&path, &text).unwrap();
        assert_eq!(holder_identity(&path), expected, "{text}");
    }
}
