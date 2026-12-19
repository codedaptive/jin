use cjin_runner::{run_bounded, version_answer};
use std::process::Command;
use std::sync::OnceLock;

pub(super) fn rustc_vv() -> Option<String> {
    static ANSWER: OnceLock<String> = OnceLock::new();
    if ANSWER.get().is_none() {
        let answer = version_answer(run_bounded(Command::new("rustc").arg("-vV")))?;
        let _ = ANSWER.set(answer);
    }
    ANSWER.get().cloned()
}
