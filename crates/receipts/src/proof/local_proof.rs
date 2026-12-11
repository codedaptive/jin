use crate::lookup::Standing;

use super::CommitProof;

#[derive(Clone, Debug)]
pub struct LocalProof {
    pub proof: CommitProof,
    pub standings: Vec<Standing>,
    pub local: Vec<bool>,
}
