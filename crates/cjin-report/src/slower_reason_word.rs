use crate::SlowerReason;

impl SlowerReason {
    pub fn word(self) -> &'static str {
        match self {
            Self::TingNotReady => "ting-not-ready",
            Self::StoreUnusable => "store-unusable",
            Self::Untraced => "untraced",
            Self::CheckDeadline => "check-deadline",
        }
    }
}
