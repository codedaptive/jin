use crate::{Ended, RunFault};

impl Ended {
    pub(crate) fn build_output(self, what: &str, reason: &str) -> Result<String, RunFault> {
        let prefix = self.status.map_or("", |status| crate::build_prefix(status.code(), crate::exit_signal(&status)));
        self.output(what, reason).map_err(|error| match error {
            RunFault::Failed(message) => RunFault::Failed(format!("{prefix}{message}")),
            stopped => stopped,
        })
    }
}

#[cfg(test)]
#[path = "build_output_tests.rs"]
mod tests;
