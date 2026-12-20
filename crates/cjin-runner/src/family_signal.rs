use crate::{Family, ProcessTable};

impl<P: ProcessTable> Family<P> {
    pub(crate) fn signal(&self, _root: u32, signal: i32) {
        for &pid in self.seen.keys() {
            self.procs.signal(pid, signal);
        }
    }
}
