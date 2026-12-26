#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Cut(cjin_runner::StopKind),
    Quiet,
}
