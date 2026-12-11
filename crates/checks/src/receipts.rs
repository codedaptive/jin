#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Receipts {
    #[default]
    Shared,
    Local,
}

#[path = "check_index_receipts.rs"]
mod check_index_receipts;
