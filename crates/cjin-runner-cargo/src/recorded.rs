use super::origin::Origin;
use std::path::Path;

pub(super) fn recorded(cache: &Path) -> bool {
    Origin::read(cache).is_some_and(|origin| origin.sources.is_some())
}

#[cfg(test)]
#[path = "recorded_tests.rs"]
mod tests;
