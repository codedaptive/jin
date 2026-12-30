use super::{artifacts::Artifacts, Cargo};

impl Cargo<'_> {
    pub fn finish_builds(&self) {
        if self.store.deferred() {
            self.store.prebuilt.lock().unwrap_or_else(|e| e.into_inner()).clear();
        }
        self.builds.lock().unwrap_or_else(|e| e.into_inner()).clear();
        *self.outputs.lock().unwrap_or_else(|e| e.into_inner()) = Artifacts::default();
    }
}
