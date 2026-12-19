#[derive(Debug)]
pub(crate) enum Unwritten {
    Blocked,
    Stopped,
    Closed,
    Failed(std::io::Error),
}
