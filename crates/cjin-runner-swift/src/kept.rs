#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Kept {
    pub(crate) holders: Vec<String>,
    pub(crate) file: Option<String>,
}
