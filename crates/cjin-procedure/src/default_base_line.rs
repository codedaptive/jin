use crate::DefaultBase;

impl DefaultBase {
    pub fn line(self, base: &str) -> Option<String> {
        match self {
            DefaultBase::ForkPoint => Some(format!(
                "no upstream: taken against the fork point from develop ({base}); give --base <rev> to take another"
            )),
            DefaultBase::Head => {
                Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work".into())
            }
            DefaultBase::None => None,
        }
    }
}
