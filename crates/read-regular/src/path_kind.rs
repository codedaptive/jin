#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Regular,
    Directory,
    Special,
    Absent,
    Unreadable,
}
