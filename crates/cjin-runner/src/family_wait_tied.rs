use crate::wait_stoppable::{wait_on, Watched};
use crate::{Family, WaitEnd};
use std::process::Child;
use std::time::Instant;

impl Family {
    pub(crate) fn wait_tied(
        &mut self, child: &mut Child, until: Option<Instant>, tie: fn(Instant, Instant) -> bool, owns_family: bool,
    ) -> Result<WaitEnd, String> {
        let mut watched = Watched { child, family: self };
        wait_on(
            &mut watched,
            (until, crate::deadline()),
            tie,
            owns_family,
            || (crate::stop_requested(), crate::stop_due()),
            crate::stop_requested_at,
            |after_stop| {
                if procio::ended_by_jin(crate::stop_requested(), !after_stop) {
                    crate::note_run_end();
                }
            },
        )
    }
}
