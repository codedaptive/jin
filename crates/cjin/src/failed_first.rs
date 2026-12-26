use crate::context::FailedRoots;
use cjin_cases::RunnerConfig;
use cjin_runner::ListingError;

pub(crate) struct FailedFirst<R> {
    inner: R,
    failed: FailedRoots,
}

impl<R> FailedFirst<R> {
    pub(crate) fn new(inner: R, failed: FailedRoots) -> Self {
        Self { inner, failed }
    }

    pub(crate) fn inner(&self) -> &R {
        &self.inner
    }

    pub(crate) fn map(self, change: impl FnOnce(R) -> R) -> Self {
        Self { inner: change(self.inner), failed: self.failed }
    }

    pub(crate) fn listed<T>(
        &self, runner: &RunnerConfig, root: &str, list: impl FnOnce(&R) -> Result<T, ListingError>,
    ) -> Result<T, ListingError> {
        match self.failed.get(&(runner.name.clone(), root.to_string())) {
            Some(text) => Err(ListingError::Fatal(text.clone())),
            None => list(&self.inner),
        }
    }
}
