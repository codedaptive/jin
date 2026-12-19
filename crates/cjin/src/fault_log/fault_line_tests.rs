use super::fault_line;

#[test]
fn fault_line_rows() {
    let tail = format!("{}/end", "x".repeat(1957));
    for (folder, expected) in [
        ("/repo", "/repo"),
        ("/a\"b", r#"/a\"b"#),
        (&format!("/old/界{tail}"), tail.as_str()),
    ] {
        assert_eq!(fault_line("t", "ccjin", "v", "git", folder, 1.28),
            format!(r#"{{"time":"t","tool":"ccjin","version":"v","reason":"git","folder":"{expected}","minutes_lost":1.3}}"#));
    }
}
