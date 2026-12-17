/// How a test reaches a zone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Passage {
    /// All paths cross the interface.
    Through,
    /// A path bypasses the interface.
    Around,
    /// The index cannot distinguish the two.
    CannotSay,
}
