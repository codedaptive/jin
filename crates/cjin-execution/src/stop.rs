#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Bound,
    Signal,
    Quiet,
}
