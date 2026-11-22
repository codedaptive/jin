use crate::lookup::SignedStanding;

use super::CommitProof;

/// What a commit proves under a caller's narrowing and trusted keys (spec s7 guard 4, s12): the proof, and where each
/// of its checks stands with its standing receipt's signature.
#[derive(Clone, Debug)]
pub struct SignedProof {
    /// The commit's proof; `proof.checks[i].receipt` is the standing receipt of that check only when it counts.
    pub proof: CommitProof,
    /// `standings[i]` is where `proof.checks[i]` stands, with the signature of the receipt that stands.
    pub standings: Vec<SignedStanding>,
}
