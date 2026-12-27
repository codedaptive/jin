use crate::wait_stoppable::{wait_on, Watched};
use crate::{Family, WaitEnd};
use std::process::Child;
use std::time::Instant;

impl Family {
    pub fn wait(&mut self, child: &mut Child, until: Option<Instant>) -> Result<WaitEnd, String> {
        let mut watched = Watched { child, family: self };
        wait_on(
            &mut watched,
            until,
            crate::deadline(),
            || (crate::stop_requested(), crate::stop_due()),
            crate::stop_requested_at,
            |after_stop| {
                if after_stop {
                    crate::note_run_end();
                }
            },
        )
    }
}
