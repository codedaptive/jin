use crate::{status_in_flight::status_in_flight, CliTing};
use std::time::Instant;

impl CliTing {
    pub(crate) fn in_flight(&self, until: Option<Instant>) -> bool {
        let Ok((exit, stdout, _)) = self.call(&["status", "--json", &self.top.to_string_lossy()], None, until) else {
            return true;
        };
        status_in_flight(exit.success(), &stdout)
    }
}
