use super::Cargo;
use cjin_runner::ListingError;

impl Cargo<'_> {
    pub(super) fn untracked_failure(&self, root: &str, message: &str, untracked: &[String]) -> ListingError {
        let detail = cjin_runner::untracked_detail(message, untracked, "Cargo build");
        self.untracked_failed.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned());
        ListingError::Fatal(detail)
    }
}

#[cfg(test)]
#[path = "untracked_failure_tests.rs"]
mod tests;
