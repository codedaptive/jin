#[cfg(unix)]
use crate::{Family, ProcessTable};

#[cfg(unix)]
impl<P: ProcessTable> Family<P> {
    pub(crate) fn term(&mut self, root: u32) {
        self.look(root);
        self.signal(root, libc::SIGTERM);
    }
}
