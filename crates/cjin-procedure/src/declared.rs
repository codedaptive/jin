#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Declared {
    Listed(String),
    Unlisted(String),
    Undeclared,
}
