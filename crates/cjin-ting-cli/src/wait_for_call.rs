use crate::held::Held;
use crate::run::stopped;
use crate::CliTing;
use cjin_ting::{NotYetWhy, TingError};
use std::process::ExitStatus;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn wait_for_call(&self, held: &mut Held, args: &[&str], until: Option<Instant>) -> Result<ExitStatus, TingError> {
        loop {
            if cjin_runner::stop_requested() {
                held.stop();
                return Err(crate::told_to_stop::told_to_stop(args));
            }
            if let Some(status) = held.child.try_wait().map_err(|e| TingError::Other(e.to_string()))? {
                return Ok(status);
            }
            if self.past_deadline() {
                held.stop();
                return Err(stopped(args));
            }
            if until.is_some_and(|end| Instant::now() >= end) {
                held.stop();
                return Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent });
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
