#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DepGap {
    Absent(String),
    Unreadable(String),
}

impl DepGap {
    pub(super) fn reason(&self) -> &str {
        match self {
            Self::Absent(reason) | Self::Unreadable(reason) => reason,
        }
    }
}
