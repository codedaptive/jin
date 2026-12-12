use super::held_by_enclosing_run;

#[test]
fn only_a_live_enclosing_holder_counts() {
    let tmp = tempfile::tempdir().unwrap();
    for (holder, with_token, expected) in [
        #[cfg(unix)]
        (std::os::unix::process::parent_id(), false, true),
        #[cfg(windows)]
        (4, true, true),
        (std::process::id(), true, false),
        (u32::MAX, true, false),
    ] {
        let token = tmp.path().join(format!("{holder}-run-token-ab12"));
        if with_token {
            std::fs::write(&token, "").unwrap();
        }
        assert_eq!(held_by_enclosing_run(holder, tmp.path(), with_token.then_some(token.as_os_str())), expected, "{holder}");
    }
}
