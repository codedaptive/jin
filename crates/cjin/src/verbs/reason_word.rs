use super::not_known_reason::Reason;

impl Reason {
    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Changed => "changed",
            Self::NotChecked => "not-checked",
            Self::StoreUnusable => "store-unusable",
        }
    }
}
