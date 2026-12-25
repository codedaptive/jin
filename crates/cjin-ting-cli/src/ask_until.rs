use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::NOT_ASKED_PAST_DEADLINE;
use std::time::Instant;

impl CliTing {
    pub(crate) fn ask_until(&self, window: Instant, until: Option<Instant>) -> Result<Instant, CatchUpError> {
        let asked = Instant::now();
        if [until, self.deadline].into_iter().flatten().any(|end| asked >= end) {
            return Err(self.cut_or(until, CatchUpError::Behind(NOT_ASKED_PAST_DEADLINE.into())));
        }
        let question_end = asked + self.question_bound;
        Ok(if asked < window { window } else { until.map_or(question_end, |until| until.min(question_end)) })
    }
}
