use super::Launches;

impl<'a, R> Launches<'a, R> {
    pub(crate) fn new(inner: R) -> Self {
        Self { inner, launch: None }
    }
}
