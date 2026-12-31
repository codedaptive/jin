use crate::{status_in_flight::status_in_flight, status_work::StatusWork, CliTing};
use cjin_ting::{NotReady, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn in_flight(&self, until: Option<Instant>) -> Result<StatusWork, TingError> {
        match self.call(&["status", "--json", &self.top.to_string_lossy()], None, until) {
            Err(stop @ (TingError::Stopped(..) | TingError::NotReady(NotReady::Stopped(..)))) => Err(stop),
            Err(_) => Ok(StatusWork::Unread),
            Ok((exit, stdout, _)) => Ok(status_in_flight(exit.success(), &stdout, &self.top)),
        }
    }
}
