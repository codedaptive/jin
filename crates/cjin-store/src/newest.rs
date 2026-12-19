#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Newest {
    Usable(String),
    Unusable,
}
