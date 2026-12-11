use receipts::{Outcome, Verdict};

use super::LearnRun;
use crate::CheckRun;

impl LearnRun {
    pub fn broken(reason: String) -> LearnRun {
        let outcome = Outcome { verdict: Verdict::Broken, reason, exit_code: None };
        LearnRun {
            run: CheckRun { outcome, ..CheckRun::default() },
            left_out: Vec::new(),
            ignored: Vec::new(),
            unseen: Vec::new(),
            read_error: None,
        }
    }
}
