use crate::{Ended, RunFault, StepFault};

impl Ended {
    pub(crate) fn build_output(self, what: &str, reason: &str) -> Result<String, StepFault> {
        let prefix = self.status.map_or("", |status| crate::build_prefix(status.code(), crate::exit_signal(&status)));
        self.output(what, reason).map_err(|error| match error {
            StepFault::Run(RunFault::Failed(message)) => format!("{prefix}{message}").into(),
            stopped => stopped,
        })
    }
}

#[cfg(test)]
#[path = "build_output_tests.rs"]
mod tests;
