use super::{ListingError, Row};

impl ListingError {
    pub fn reads(&self) -> &[Row] {
        match self {
            Self::Failed { reads, .. } => reads,
            Self::Fatal(_) | Self::Pending { .. } => &[],
        }
    }
}
