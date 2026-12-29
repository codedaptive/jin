#[derive(Default, Debug, Clone, PartialEq)]
pub struct FailedInventory {
    pub source: String,
    pub key: String,
    pub rows: Vec<cjin_rows::Row>,
    pub failure: String,
}
