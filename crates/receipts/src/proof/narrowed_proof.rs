use crate::lookup::Standing;

use super::CommitProof;

/// What a commit proves under a caller's narrowing (spec s12): the proof, and where each of its checks stands.
#[derive(Clone, Debug)]
pub struct NarrowedProof {
    /// The commit's proof; `proof.checks[i].receipt` is the receipt the whole check stands on (`whole_check_receipt`),
    /// which can be a `flaky` one that does not count (the check is flaky): `standings[i].counts` and `flaky_counts`
    /// say whether it counts.
    pub proof: CommitProof,
    /// `standings[i]` is where `proof.checks[i]` stands: its receipt with its age, whether it counts, and the named
    /// platforms with no proof.
    pub standings: Vec<Standing>,
}
