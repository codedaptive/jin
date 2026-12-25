#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnWrite {
    pub hash: String,
    pub mode: u32,
    pub ended: std::time::SystemTime,
}
