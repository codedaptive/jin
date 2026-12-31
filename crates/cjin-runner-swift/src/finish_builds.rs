use crate::Swift;

impl Swift<'_> {
    pub fn finish_builds(&self) {
        self.builds.end_call();
    }
}
