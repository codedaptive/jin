use super::Launches;

impl<'a, R> Launches<'a, R> {
    pub(crate) fn inner(&self) -> &R {
        &self.inner
    }
}
