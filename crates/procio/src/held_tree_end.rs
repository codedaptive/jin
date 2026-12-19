use crate::HeldTree;

impl HeldTree {
    pub fn end(&self) {
        #[cfg(windows)]
        if let Some(job) = &self.job {
            job.terminate();
        }
    }
}
