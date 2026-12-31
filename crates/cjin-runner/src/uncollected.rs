#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncollected {
    pub path: String,
    pub output: String,
    pub unreadable: bool,
}
