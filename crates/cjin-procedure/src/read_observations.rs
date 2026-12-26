use crate::answering::answering;
use cjin_store::{Observation, Recorded};

pub(crate) fn read_observations(observed: Option<&[Recorded]>) -> Vec<&Observation> {
    observed.map(|records| answering(records).1).unwrap_or_default()
}

#[cfg(test)]
#[path = "read_observations_tests.rs"]
mod tests;
