use crate::BaseSource;

impl BaseSource {
    pub fn sentence(&self) -> Option<String> {
        match self {
            Self::Given | Self::Upstream => None,
            Self::ForkPoint { commit } => Some(format!(
                "no upstream: taken against the fork point from develop ({commit}); give --base <rev> to take another"
            )),
            Self::Head => Some(
                "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work".into(),
            ),
        }
    }
}
