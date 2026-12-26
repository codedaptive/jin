#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    Regular { readable: bool },
    Directory,
    Special,
    Absent,
    Unreadable,
}
