use std::path::{Path, PathBuf};

use super::run_token_for::run_token_for;
use super::{RunToken, TokenAt};

#[test]
fn run_token_for_given_returns_the_given_token_and_makes_none() {
    let given = RunToken { path: PathBuf::from("/nonexistent/ccjin-run-token-for-tests"), made: vec![] };
    let mut made = None;
    let token = run_token_for(TokenAt::Given(&given), Path::new("/nonexistent/repo"), &mut made);
    assert!(token.is_ok_and(|token| std::ptr::eq(token, &given)));
    assert!(made.is_none());
}
