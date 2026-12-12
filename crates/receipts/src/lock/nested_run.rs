#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NestedRun {
    pub(crate) holder: u32,
    pub(crate) lock: String,
}
