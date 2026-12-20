#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum RootBirth {
    #[default]
    Unseen,
    Born(std::time::SystemTime),
    Gone,
}
