#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pruned {
    pub results: u64,
    pub receipts: u64,
    pub outputs: u64,
    pub bytes_before: u64,
    pub bytes_after: u64,
    pub vacuumed: bool,
    pub vacuum_error: Option<String>,
}
