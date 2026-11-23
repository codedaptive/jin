use std::fs;

use tempfile::tempdir;

use super::{new_key_pair, verify_receipt, SignatureStatus, SigningKey, SigningKeyError, TrustedKeys};

#[test]
fn new_key_pair_writes_matching_encrypted_keys() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("new-keys");
    let line = new_key_pair(&dir, "correct password").unwrap();
    let secret_path = dir.join("signing.key");
    let public_path = dir.join("signing.pub");
    assert!(secret_path.is_file());
    assert!(public_path.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&secret_path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let from_line = TrustedKeys::from_key_file(&line.0).unwrap();
    let from_public_file = TrustedKeys::from_key_file(&fs::read_to_string(public_path).unwrap()).unwrap();
    assert_eq!(from_line.keys.len(), 1);
    assert_eq!(from_public_file.keys.len(), 1);
    let key = SigningKey::load(&secret_path, "correct password").unwrap();
    let bytes = b"receipt bytes";
    let signature = minisign::sign(None, &key.secret, &bytes[..], None, None).unwrap().into_string();
    for (case, keys) in [("returned line", &from_line), ("public file", &from_public_file)] {
        assert_eq!(verify_receipt(keys, bytes, Some(signature.as_bytes())), SignatureStatus::Valid, "{case}");
    }
}

#[test]
fn new_key_pair_refuses_without_writing() {
    let temp = tempdir().unwrap();
    let existing = temp.path().join("existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("signing.key"), "keep").unwrap();
    let empty = temp.path().join("empty");
    let repo = temp.path().join("repo");
    fs::create_dir_all(repo.join(".jj")).unwrap();
    let inside = repo.join("keys");
    let rows = [
        ("existing", &existing, "password", SigningKeyError::AlreadyExists { path: existing.join("signing.key") }),
        ("empty password", &empty, "", SigningKeyError::EmptyPassword),
        (
            "inside working copy", &inside, "password",
            SigningKeyError::InsideWorkingCopy { path: inside.join("signing.key"), working_copy: repo.clone() },
        ),
    ];
    for (case, dir, password, expected) in rows {
        match new_key_pair(dir, password) {
            Err(error) => assert_eq!(error, expected, "{case}"),
            Ok(_) => panic!("{case}: expected refusal"),
        }
        assert!(!dir.join("signing.pub").exists(), "{case}");
        if dir == &existing {
            assert_eq!(fs::read_to_string(dir.join("signing.key")).unwrap(), "keep", "{case}");
        } else {
            assert!(!dir.exists(), "{case}: refusal created the directory");
        }
    }
}
