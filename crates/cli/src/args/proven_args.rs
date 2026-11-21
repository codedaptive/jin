/// `tn proven`'s options: the one commit it is asked about and how it answers.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProvenArgs {
    /// The commit as written on the line (a hash, a branch, `HEAD`); resolving it is the seam's work.
    pub commit: String,
    pub json: bool,
    /// Count only sealed runs.
    pub sealed: bool,
}
