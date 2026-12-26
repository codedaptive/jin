#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathShape {
    Regular,
    Directory,
    Special,
    Absent,
    Unreadable,
}
