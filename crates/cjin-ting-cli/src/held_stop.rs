use crate::held::Held;

impl Held {
    pub(crate) fn stop(&mut self) {
        #[cfg(windows)]
        self.family.end(self.child.id());
        cjin_runner::stop_tree(&mut self.child);
    }
}
