#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BaseSource {
    #[default]
    Given,
    Upstream,
    ForkPoint,
    Head,
}
