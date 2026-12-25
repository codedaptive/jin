// codechi:test zut
use crate::unknown_form::unknown_form;
use cjin_ting::NotReady::Incomplete;

#[test]
fn unknown_form_quotes_the_clipped_answer() {
    for (stdout, expected) in [
        (" {\"state\":5}\n".to_string(), "ccting status gave a state Jin does not know: {\"state\":5}".to_string()),
        ("x".repeat(201), format!("ccting status gave a state Jin does not know: {}", "x".repeat(200))),
    ] {
        assert_eq!(unknown_form(&stdout), Incomplete(expected), "{stdout:?}");
    }
}
