#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitEnd {
    Exited(std::process::ExitStatus),
    Stopped,
    Deadline,
}
