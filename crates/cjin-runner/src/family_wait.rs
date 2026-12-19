use crate::wait_on::wait_on;
use crate::watched::Watched;
use crate::{Family, WaitEnd};
use std::process::Child;
use std::time::Instant;

impl Family {
    pub fn wait(&mut self, child: &mut Child, until: Option<Instant>) -> Result<WaitEnd, String> {
        let mut watched = Watched { child, family: self };
        wait_on(&mut watched, until, crate::stop_requested)
    }
}
