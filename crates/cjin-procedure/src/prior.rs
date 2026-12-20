#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Prior {
    pub outcome: Option<String>,
    pub keys: Vec<String>,
}
