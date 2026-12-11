use std::path::Path;

use super::{run_token_folder, RunToken, TokenAt};

pub(crate) fn run_token_for<'a>(
    token: TokenAt<'a>,
    repo_root: &Path,
    made: &'a mut Option<RunToken>,
) -> Result<&'a RunToken, String> {
    let folder = match token {
        TokenAt::Given(given) => return Ok(given),
        TokenAt::Store => run_token_folder(repo_root),
        TokenAt::In(folder) => folder.to_path_buf(),
    };
    Ok(made.insert(RunToken::make(&folder)?))
}
