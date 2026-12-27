use super::Launches;

impl<'a, R> Launches<'a, R> {
    pub(crate) fn map(self, change: impl FnOnce(R) -> R) -> Self {
        Self { inner: change(self.inner), ..self }
    }
}
