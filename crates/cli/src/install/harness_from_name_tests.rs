use super::Harness;

#[test]
fn from_name_reads_each_name_back_and_refuses_other_text() {
    assert_eq!(Harness::from_name("claude"), Some(Harness::Claude));
    assert_eq!(Harness::from_name("codex"), Some(Harness::Codex));
    assert_eq!(Harness::from_name("grok"), Some(Harness::Grok));
    for text in ["", "Claude", "cursor", "vscode", " claude", "claude,codex"] {
        assert_eq!(Harness::from_name(text), None, "{text:?}");
    }
}
