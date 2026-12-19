use cjin_runner::{run_bounded, version_question};
use std::process::Command;
use super::rustc_answer::RUSTC_ANSWER;

pub(super) fn rustc_vv() -> Option<String> {
    if RUSTC_ANSWER.get().is_none() {
        let answer = version_question(run_bounded(Command::new("rustc").arg("-vV")), "rustc", "rustc -vV", "").ok()?;
        let _ = RUSTC_ANSWER.set(answer);
    }
    RUSTC_ANSWER.get().cloned()
}
