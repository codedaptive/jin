use std::time::Instant;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Exited { code: i32 },
    NotLaunched,
    Told,
    Hung,
    OverLimit,
    KilledByOther { signal: i32 },
    NotInstalled,
    CouldNotStart { reason: String },
    CouldNotFinish { reason: String, met: Instant },
}
