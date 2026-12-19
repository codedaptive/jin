#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NotYetWhy {
    Building,
    Queued(u64),
    Silent(u64),
}
