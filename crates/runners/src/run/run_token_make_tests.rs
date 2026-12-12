use std::path::Path;

use super::RunToken;

#[test]
fn run_token_make_reason_names_the_run_token() {
    let reason = RunToken::make(Path::new("")).expect_err("an empty folder cannot be made absolute");
    assert!(reason.starts_with("could not make the run token "), "reason: {reason}");
}
