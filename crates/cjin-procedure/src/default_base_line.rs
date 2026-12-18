use crate::DefaultBase;

impl DefaultBase {
    pub fn line(&self) -> String {
        match self {
            Self::ForkPoint(commit) => format!(
                "no upstream: taken against the fork point from develop ({commit}); give --base <rev> to take another"
            ),
            Self::Head => "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work".into(),
        }
    }
}
