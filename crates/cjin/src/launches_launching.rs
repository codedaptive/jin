use super::Launches;

impl<'a, R> Launches<'a, R> {
    pub(crate) fn launching(&self) -> &R {
        if let Some(launch) = self.launch {
            launch();
        }
        &self.inner
    }
}
