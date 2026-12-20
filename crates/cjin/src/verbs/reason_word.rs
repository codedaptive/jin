use super::not_known_reason::Reason;

impl Reason {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Changed => "changed",
            Self::Unreadable => "unreadable",
            Self::NoLevel => "no-level",
            Self::Level => "level",
            Self::Unplaced => "unplaced",
            Self::NotChecked => "not-checked",
            Self::StoreUnusable => "store-unusable",
        }
    }
}
