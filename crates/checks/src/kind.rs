//! What kind of proof a check is (spec s4 `kind`, s10, s15).

/// The check's `kind`; `Test` when the file names none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A test command whose results a runner reads.
    Test,
    /// A command whose exit status is the verdict.
    Command,
    /// A drive (spec s15): parsed and kept; no behaviour in this crate.
    Drive,
    /// A measure (spec s15): its numbers are read and checked (see `CheckIndex::measure_numbers`); running it is not
    /// this crate's.
    Measure,
    /// A model (spec s15): parsed and kept; no behaviour in this crate.
    Model,
}
