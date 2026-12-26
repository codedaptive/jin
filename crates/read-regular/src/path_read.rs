#[derive(Debug, PartialEq, Eq)]
pub enum PathRead {
    Bytes(Vec<u8>),
    Directory,
    Special,
    Absent,
    Unreadable,
}
