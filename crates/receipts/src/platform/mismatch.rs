/// What keeps a receipt from answering here (spec s8): the platform it was made on, or the first recorded tool whose
/// version this machine does not match. An unreadable version, recorded or current, is carried as
/// `UNREADABLE_VERSION`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mismatch {
    /// The receipt was made on another platform.
    Platform {
        /// The platform the receipt records.
        recorded: String,
        /// This machine's platform.
        current: String,
    },
    /// A tool the receipt records is not at the same readable version here.
    Tool {
        /// The tool's name.
        name: String,
        /// The version the receipt records.
        recorded: String,
        /// The version this machine has; `None` when this machine gives no version for that tool.
        current: Option<String>,
    },
}
