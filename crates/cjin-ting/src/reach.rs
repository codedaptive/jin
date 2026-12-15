use std::collections::{BTreeMap, BTreeSet};

/// Tests downstream of a set of changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reach {
    /// Test paths and their declared levels, where present.
    pub tests: BTreeMap<String, Option<String>>,
    /// Tests with no certain path from any change.
    pub uncertain: BTreeSet<String>,
    /// Whether Ting reports a complete traversal.
    pub complete: bool,
}

impl Default for Reach {
    fn default() -> Self {
        Self { tests: BTreeMap::new(), uncertain: BTreeSet::new(), complete: true }
    }
}
