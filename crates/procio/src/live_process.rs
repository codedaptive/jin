#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveProcess {
    pub born: std::time::SystemTime,
    pub parent: u32,
}
