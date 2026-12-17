use crate::HeldTest;
use std::collections::BTreeMap;

/// What a pass of one node at one level holds: the node's code hash, the state of each file of the node (so the next
/// run can name what changed without a base), the bytes' hash of each declared `outside` file its tests carry, the
/// tests that passed, the ids of the receipts below it that it relied on, and what it stands for: `complete` when its
/// tests are every test of its node at its level, otherwise only the tests that have results. A receipt is only ever a
/// pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub node: String,
    pub level: String,
    pub code: String,
    pub files: BTreeMap<String, String>,
    pub outside: BTreeMap<String, String>,
    pub tests: Vec<HeldTest>,
    pub children: Vec<String>,
    pub complete: bool,
}
