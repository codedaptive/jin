#[cfg(unix)]
use crate::{Family, ProcessTable};

#[cfg(unix)]
impl<P: ProcessTable> Family<P> {
    pub(crate) fn signal(&self, signal: i32) {
        for (&pid, &born) in &self.seen {
            if self.procs.live(pid).is_some_and(|live| live.born == born) {
                self.procs.signal(pid, signal);
            }
        }
    }
}
