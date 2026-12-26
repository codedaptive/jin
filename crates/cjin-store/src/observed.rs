use super::{MissingHistory, Observation};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observed {
    Read(Vec<Observation>),
    Missing(MissingHistory),
}
