use super::{producer_error::ProducerError, Cargo, RunError};

impl Cargo<'_> {
    pub(super) fn unless_cut<T>(&self, owner: &str, result: Result<T, impl Into<ProducerError>>) -> Result<Option<T>, RunError> {
        match result.map_err(Into::<ProducerError>::into) {
            Ok(value) => Ok(Some(value)),
            Err(ProducerError::Stopped(stop)) => Err(self.bound_faults.attach_run(owner, stop.into())),
            Err(ProducerError::Tool(met)) => Err(cjin_runner::StepFault::from(met).into()),
            Err(_) => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "unless_cut_tests.rs"]
mod tests;
