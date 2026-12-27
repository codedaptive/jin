use super::Launches;

impl<'a, R> Launches<'a, R> {
    pub(crate) fn with_launch(self, launch: &'a (dyn Fn() + Sync)) -> Self {
        Self { launch: Some(launch), ..self }
    }
}
