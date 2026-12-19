use crate::Report;

impl Report {
    pub(crate) fn skipped(&self) -> Vec<&str> {
        self.ran.iter().filter(|r| r.outcome == "skipped").map(|r| r.case.id.as_str()).collect()
    }
}

#[cfg(test)]
#[path = "skipped_tests.rs"]
mod tests;
