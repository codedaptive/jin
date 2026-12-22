use crate::Family;

impl Family {
    #[cfg(unix)]
    pub(crate) fn term(&mut self, root: u32) {
        self.look(root);
        crate::family_end::signal(&self.seen, libc::SIGTERM);
    }
}
