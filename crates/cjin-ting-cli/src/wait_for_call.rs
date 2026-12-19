use crate::run::stopped;
use crate::CliTing;
use cjin_ting::{NotYetWhy, TingError};
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn wait_for_call(&self, child: &mut Child, args: &[&str], until: Option<Instant>) -> Result<ExitStatus, TingError> {
        loop {
            if cjin_runner::stop_requested() {
                cjin_runner::stop_tree(child);
                return Err(crate::told_to_stop::told_to_stop(args));
            }
            if let Some(status) = child.try_wait().map_err(|e| TingError::Other(e.to_string()))? {
                return Ok(status);
            }
            if self.past_deadline() {
                cjin_runner::stop_tree(child);
                return Err(stopped(args));
            }
            if until.is_some_and(|end| Instant::now() >= end) {
                cjin_runner::stop_tree(child);
                return Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Silent });
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
