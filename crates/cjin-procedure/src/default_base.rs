#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DefaultBase {
    #[default]
    None,
    ForkPoint,
    Head,
}
