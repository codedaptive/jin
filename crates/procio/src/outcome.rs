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
}
