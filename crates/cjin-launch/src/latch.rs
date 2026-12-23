use std::sync::OnceLock;

#[derive(Default)]
pub(crate) struct Latch {
    pub(crate) unusable: OnceLock<String>,
    pub(crate) refused: OnceLock<String>,
}

impl Latch {
    pub(crate) fn can_write(&self) -> bool {
        self.unusable.get().is_none() && self.refused.get().is_none()
    }
}

#[cfg(test)]
#[path = "latch_tests.rs"]
mod tests;
