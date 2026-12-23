#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stat {
    Gone,
    Unreadable,
    Untimed,
    At(std::time::SystemTime),
}
