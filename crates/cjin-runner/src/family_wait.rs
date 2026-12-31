use crate::{Family, WaitEnd};
use std::process::Child;
use std::time::Instant;

impl Family {
    pub fn wait(&mut self, child: &mut Child, until: Option<Instant>) -> Result<WaitEnd, String> {
        self.wait_tied(child, until, procio::stop_before, false)
    }
}
