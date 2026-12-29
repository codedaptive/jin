use crate::{DamagedRecord, Observation};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    Read(Observation),
    Damaged(DamagedRecord),
}
