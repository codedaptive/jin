#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefaultBase {
    ForkPoint(String),
    Head,
}
