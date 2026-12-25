use crate::{bound_cut::bound_cut, CliTing};
use std::time::Instant;

impl CliTing {
    pub(crate) fn within_cut(&self, own_end: Option<Instant>) -> bool {
        !cjin_runner::stop_requested() && bound_cut(self.deadline, own_end)
    }
}
