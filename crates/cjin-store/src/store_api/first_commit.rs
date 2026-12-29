#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum FirstCommit {
    #[default]
    None,
    Id(String),
    Unreadable(String),
}
