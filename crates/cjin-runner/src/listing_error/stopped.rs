use super::ListingError;

impl ListingError {
    pub fn stopped(&self) -> bool {
        match self {
            Self::Fatal(message) | Self::Pending { message, .. } | Self::Failed { message, .. } => crate::ended_by_stop(message),
        }
    }
}

#[cfg(test)]
#[path = "stopped_tests.rs"]
mod tests;
