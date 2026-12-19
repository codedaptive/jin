pub(crate) fn commit_answer(ended: crate::Ended, stopped: bool) -> Option<String> {
    if stopped {
        return None;
    }
    Some(ended.output("git rev-parse", "git").ok()?.trim().into())
}

#[cfg(test)]
#[path = "commit_answer_tests.rs"]
mod tests;
