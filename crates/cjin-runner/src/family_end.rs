#[cfg(unix)]
use crate::{Family, ProcessTable};

#[cfg(unix)]
impl<P: ProcessTable> Family<P> {
    pub(crate) fn end(&mut self, root: u32) {
        self.look(root);
        self.signal(root, libc::SIGSTOP);
        self.look(root);
        self.signal(root, libc::SIGSTOP);
        self.signal(root, libc::SIGKILL);
    }
}
