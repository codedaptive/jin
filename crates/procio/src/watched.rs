use std::time::{Duration, Instant};

use crate::outcome::Outcome;

pub(crate) struct Watched {
    pub(crate) outcome: Outcome,
    pub(crate) cpu: Option<Duration>,
    pub(crate) seen: Option<Instant>,
    pub(crate) ended_by_jin: bool,
}
