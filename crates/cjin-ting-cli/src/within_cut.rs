use crate::CliTing;
use std::time::Instant;

impl CliTing {
    pub(crate) fn within_cut(&self, own_end: Option<Instant>) -> bool {
        !cjin_runner::stop_requested() && self.deadline.is_some_and(|bound| own_end.is_none_or(|own| bound < own))
    }
}
