//! `Outcome`: how a run ended.

/// How a run ended. Only `Exited` carries an exit code; a program that could not start or is not installed is never
/// reported as an exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The program exited by itself with this code.
    Exited { code: i32 },
    /// Tensile stopped the tree: no output and under 1% CPU for the whole hang window.
    Hung,
    /// Tensile stopped the tree: it ran past the wall-clock limit.
    OverLimit,
    /// The program was ended by this signal, which Tensile did not send.
    KilledByOther { signal: i32 },
    /// The program was not found: not on PATH, or no file at the path given. Never an exit code.
    NotInstalled,
    /// The program was found but could not be started, or ended in a way that reads as neither an exit nor a
    /// signal. Never an exit code.
    CouldNotStart { reason: String },
}
