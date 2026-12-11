use std::path::Path;
use std::process;

use super::run_token::RunToken;
use super::run_token_name::run_token_name;
use super::run_token_random::random;

impl RunToken {
    pub fn make(folder: &Path) -> Result<RunToken, String> {
        RunToken::make_named(folder, run_token_name(process::id(), random(0)))
    }
}
