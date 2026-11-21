use std::path::PathBuf;

use super::{CheckProof, CommitProof};
use crate::key::ReceiptKey;
use crate::receipt::ReceiptFileError;

#[test]
fn commit_proof_clone_keeps_every_part() {
    let proof = CommitProof {
        commit: "0123abcd".into(),
        has_check_file: true,
        checks: vec![CheckProof {
            check: "unit".into(),
            key: ReceiptKey { code: "c0de".into(), definition: "ab12".into() },
            receipt: None,
        }],
        problems: vec![checks::Problem {
            file: "tensile.toml".into(),
            line: 3,
            col: 1,
            what: "bad".into(),
            fix: "fix it".into(),
        }],
        refused: vec![ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/x.json") }],
    };
    let copy = proof.clone();
    assert_eq!(copy.commit, "0123abcd");
    assert!(copy.has_check_file);
    assert_eq!(copy.checks[0].check, "unit");
    assert_eq!(copy.problems[0].line, 3);
    assert_eq!(copy.refused, vec![ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/x.json") }]);
}
