pub struct Fault {
    pub reason: String,
    pub slower_path: String,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "tool fault: {}; slower path: {}", self.reason, self.slower_path)
    }
}
