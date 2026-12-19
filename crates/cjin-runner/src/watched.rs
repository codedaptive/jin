use crate::waitable::Waitable;
use std::process::{Child, ExitStatus};

pub(crate) struct Watched<'a> {
    pub(crate) child: &'a mut Child,
    pub(crate) family: &'a mut crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn look(&mut self) {
        self.family.look(self.child.id());
    }

    fn stop_tree(&mut self) {
        self.family.stop(self.child);
    }
}
