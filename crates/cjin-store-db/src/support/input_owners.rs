use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct InputOwners {
    pub(super) positions: Option<HashMap<usize, String>>,
}

impl InputOwners {
    pub(crate) const FALLBACK: &str = "the store's input sets";
    pub(super) const LINK_COLUMNS: &[&str] = &["scope", "owner", "key", "digest"];
}

#[cfg(test)]
#[path = "input_owners_tests.rs"]
pub(super) mod tests;
