#[derive(Debug, PartialEq, Eq)]
pub enum PathRead {
    Bytes { bytes: Vec<u8>, executable: bool },
    Directory,
    Special,
    Absent,
    Unreadable,
}
