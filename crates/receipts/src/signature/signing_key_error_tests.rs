use std::path::PathBuf;

use super::SigningKeyError;

#[test]
fn display_names_actionable_tokens() {
    let path = PathBuf::from("/keys/signing.key");
    let working_copy = PathBuf::from("/repos/project");
    let rows = [
        (SigningKeyError::Missing { path: path.clone() }, vec!["no signing key", "/keys/signing.key"]),
        (SigningKeyError::WrongPassword { path: path.clone() }, vec!["wrong password", "/keys/signing.key"]),
        (
            SigningKeyError::Unreadable { path: path.clone(), why: "bad key".into() },
            vec!["/keys/signing.key", "bad key"],
        ),
        (SigningKeyError::AlreadyExists { path: path.clone() }, vec!["/keys/signing.key"]),
        (
            SigningKeyError::InsideWorkingCopy { path: path.clone(), working_copy },
            vec!["/keys/signing.key", "/repos/project"],
        ),
        (SigningKeyError::EmptyPassword, vec!["password"]),
        (SigningKeyError::Write { path, why: "disk full".into() }, vec!["/keys/signing.key", "disk full"]),
    ];
    for (error, tokens) in rows {
        let text = error.to_string();
        for token in tokens {
            assert!(text.contains(token), "{error:?}: {text:?} lacks {token:?}");
        }
    }
}
