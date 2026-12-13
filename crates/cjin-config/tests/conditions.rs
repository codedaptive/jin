use cjin_config::config_from_text;
#[test]
fn accepts_known_kinds_with_defaults() {
    let c = config_from_text("[[runner]]\nname='rs'\nkind='cargo'\n[[runner]]\nname='py'\nkind='pytest'", "jin.toml".as_ref())
        .unwrap();
    assert_eq!(c.runners.len(), 2);
    assert_eq!(c.feedback.max_depth, 3);
    assert!(c.feedback.recommendations);
}
#[test]
fn rejects_old_unknown_and_malformed_config() {
    for text in ["[[check]]", "[[runner]]\nname='x'\nkind='shell'", "unknown=1", "["] {
        assert!(config_from_text(text, "local.toml".as_ref()).unwrap_err().contains("local.toml"));
    }
}
