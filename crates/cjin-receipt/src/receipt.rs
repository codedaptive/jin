use crate::HeldTest;

/// Evidence for one code hash, with the ids of the child receipts it relies on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub node: String,
    pub level: String,
    pub code: String,
    pub tests: Vec<HeldTest>,
    pub children: Vec<String>,
    pub outcome: String,
}
