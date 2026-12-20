#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveProcess {
    pub born: std::time::Duration,
    pub parent: u32,
}
