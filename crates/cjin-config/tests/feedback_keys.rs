// codechi:test zut
use cjin_cases::ToolFault;
use cjin_config::config_from_table;

#[test]
fn feedback_programs_and_interfaces_load_as_written_or_empty() {
    let rows: [(&str, &[&str], &[&str]); 3] = [
        ("[feedback]\nprograms = [\"ccvcs\"]\ninterfaces = [\"ccvcslib\"]", &["ccvcs"], &["ccvcslib"]),
        ("[feedback]\nrecommendations = false", &[], &[]),
        ("", &[], &[]),
    ];
    for (text, programs, interfaces) in rows {
        let config = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_or_else(|e| panic!("{text:?}: {e}"));
        assert_eq!(config.feedback.programs, programs, "{text:?}");
        assert_eq!(config.feedback.interfaces, interfaces, "{text:?}");
    }
}

#[test]
fn an_unknown_feedback_key_beside_the_known_ones_is_refused_by_name() {
    let text = "[feedback]\nprograms = [\"ccvcs\"]\ninterfaces = [\"ccvcslib\"]\ntargets = [\"x\"]";
    let error = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
    assert_eq!(ToolFault::from_text(&error).unwrap().reason, "bad-config");
    let cause = ToolFault::cause(&error).unwrap();
    assert!(cause.starts_with("jin.toml: "), "{cause}");
    assert!(cause.contains("unknown field `targets`"), "{cause}");
}
