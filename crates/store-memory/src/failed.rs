use cjin_store::{Observation, SKIPPED};

pub(super) fn failed(obs: &Observation) -> bool {
    !matches!(obs.outcome.as_str(), "pass" | SKIPPED)
}
