use std::path::Path;

use super::RunToken;

#[test]
fn run_token_make_named_reason_names_the_first_name_given() {
    let first = "4242-run-token-0123456789abcdef0123456789abcdef".to_string();
    let reason = RunToken::make_named(Path::new(""), first).expect_err("an empty folder cannot be made absolute");
    let expected = "could not make the run token 4242-run-token-0123456789abcdef0123456789abcdef: ";
    assert!(reason.starts_with(expected), "reason: {reason}");
}
