use crate::lookup::Standing;

use super::CommitProof;

/// What a commit proves under a caller's narrowing (spec s12): the proof, and where each of its checks stands.
#[derive(Clone, Debug)]
pub struct NarrowedProof {
    /// The commit's proof; `proof.checks[i].receipt` is the standing receipt of that check only when it counts.
    pub proof: CommitProof,
    /// `standings[i]` is where `proof.checks[i]` stands: its receipt with its age, whether it counts, and the named
    /// platforms with no proof.
    pub standings: Vec<Standing>,
}
