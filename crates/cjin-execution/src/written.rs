use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Written {
    pub changed: SystemTime,
    pub identity: (u64, u64),
    pub size: u64,
    pub mode: u32,
}
