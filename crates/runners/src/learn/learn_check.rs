use std::path::Path;

use checks::Check;
use receipts::{Outcome, Verdict};

use super::{learn_check_with_token, LearnRun};
use crate::run::{run_token_folder, RunToken};
use crate::{CheckRun, Watch};

pub fn learn_check(check: &Check, repo_root: &Path, log: &Path, scratch: &Path, watch: &Watch) -> LearnRun {
    match RunToken::make(&run_token_folder(repo_root)) {
        Ok(token) => learn_check_with_token(check, repo_root, log, scratch, watch, &token),
        Err(reason) => {
            let outcome = Outcome { verdict: Verdict::Broken, reason, exit_code: None };
            let run = CheckRun { outcome, ..CheckRun::default() };
            LearnRun { run, left_out: Vec::new(), ignored: Vec::new(), unseen: Vec::new(), read_error: None }
        }
    }
}
