use crate::SlowerReason;

impl SlowerReason {
    pub fn tool(self) -> &'static str {
        match self {
            Self::TingNotReady => "ccting",
            Self::StoreUnusable | Self::Untraced | Self::CheckDeadline => "ccjin",
        }
    }
}
