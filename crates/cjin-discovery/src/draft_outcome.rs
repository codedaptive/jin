use cjin_store::UnsettledListingOutcome;

pub(crate) enum DraftOutcome {
    Listed { tests: Vec<String>, ignored: Vec<String>, test_files: Vec<(String, String)> },
    Failed { failure: String },
}

impl DraftOutcome {
    pub(crate) fn as_unsettled(&self) -> UnsettledListingOutcome<'_> {
        match self {
            DraftOutcome::Listed { tests, ignored, test_files } => {
                UnsettledListingOutcome::Listed { tests, ignored, needs_features: None, test_files }
            }
            DraftOutcome::Failed { failure } => UnsettledListingOutcome::Failed { failure },
        }
    }
}
