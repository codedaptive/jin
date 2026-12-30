#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingPublication {
    Run(usize),
    Listing(usize),
}
