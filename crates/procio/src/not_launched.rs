use crate::{Outcome, RunReport};
use std::time::Duration;

pub(crate) const NOT_LAUNCHED: RunReport = RunReport { outcome: Outcome::Told, wall: Duration::ZERO, cpu: None };
