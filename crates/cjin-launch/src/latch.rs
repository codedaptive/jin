use std::sync::OnceLock;

#[derive(Default)]
pub(crate) struct Latch {
    pub(crate) unusable: OnceLock<String>,
    pub(crate) refused: OnceLock<String>,
}

#[cfg(test)]
#[path = "latch_tests.rs"]
mod tests;
