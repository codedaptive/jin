use ccvcslib::{VcsError, VcsFailure};

use super::{CommitFilesError, ProofError};
use crate::entries::EntriesError;

#[test]
fn commit_files_error_display_and_into_proof_error() {
    let rows = [
        (
            CommitFilesError::NoSuchCommit("nope".into()),
            "no such commit: nope",
            ProofError::NoSuchCommit("nope".into()),
            "no such commit: nope",
        ),
        (
            CommitFilesError::Git(VcsError::Failed(VcsFailure::from("bad object"))),
            "git failed: bad object",
            ProofError::Entries(EntriesError::Git("bad object".into())),
            "cannot read the commit: git failed: bad object",
        ),
        (
            CommitFilesError::Git(VcsError::Unavailable),
            "git failed: version control unavailable",
            ProofError::Entries(EntriesError::Git("version control unavailable".into())),
            "cannot read the commit: git failed: version control unavailable",
        ),
    ];
    for (error, text, proof, proof_text) in rows {
        assert_eq!(error.to_string(), text, "{error:?}");
        let mapped = ProofError::from(error);
        assert_eq!(mapped, proof);
        assert_eq!(mapped.to_string(), proof_text);
    }
}
