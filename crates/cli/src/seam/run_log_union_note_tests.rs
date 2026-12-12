use super::run_log_union_note::run_log_union_note;

#[test]
fn notes_the_missing_union_rule() {
    let note = Some("jin.toml: .gitattributes has no validation/jin/**/runs.log merge=union line: add it after validation/jin/** -diff merge=binary");
    for (text, expected) in [
        (None, note),
        (Some("validation/jin/** -diff merge=binary\n"), note),
        (Some("validation/jin/**/runs.log merge=union extra"), note),
        (Some("other\nvalidation/jin/**/runs.log merge=union\r\n"), None),
    ] {
        assert_eq!(run_log_union_note(text).as_deref(), expected, "{text:?}");
    }
}
