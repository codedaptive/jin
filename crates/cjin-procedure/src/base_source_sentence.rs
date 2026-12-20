use crate::BaseSource;

impl BaseSource {
    pub(crate) fn sentence(self, base: &str) -> Option<String> {
        match self {
            Self::Given | Self::Upstream => None,
            Self::ForkPoint => Some(format!(
                "no upstream: taken against the fork point from develop ({base}); give --base <rev> to take another"
            )),
            Self::Head => Some(
                "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work".into(),
            ),
        }
    }
}
