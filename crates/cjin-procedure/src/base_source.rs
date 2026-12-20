#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseSource {
    Given,
    Upstream,
    ForkPoint { commit: String },
    Head,
}
