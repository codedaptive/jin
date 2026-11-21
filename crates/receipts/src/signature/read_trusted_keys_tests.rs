use tempfile::{tempdir, TempDir};

use super::test_signer::TestSigner;
use crate::git::test_repo::{git, repo_with, write};
use crate::{read_trusted_keys, verify_receipt, SignatureError, SignatureStatus};

const RECEIPT: &[u8] = b"a receipt from a test run\n";

fn repo_and_signers() -> (TempDir, [TestSigner; 4]) {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let signers = [TestSigner::new(), TestSigner::new(), TestSigner::new(), TestSigner::new()];
    repo_with(repo, &[("initial.txt", "initial\n")]);
    git(repo, &["branch", "no-keys"]);

    let main_keys = format!(
        "# approved keys\n\nuntrusted comment: minisign public key\n{}\n{}\n",
        signers[0].key_file_text(),
        signers[1].key_file_text()
    );
    write(repo, "validation/tensile.pub", &main_keys);
    git(repo, &["add", "validation/tensile.pub"]);
    git(repo, &["commit", "-m", "trust main keys"]);

    git(repo, &["checkout", "-b", "judged"]);
    write(repo, "validation/tensile.pub", &format!("{main_keys}{}\n", signers[2].key_file_text()));
    git(repo, &["add", "validation/tensile.pub"]);
    git(repo, &["commit", "-m", "add branch key"]);

    git(repo, &["checkout", "main"]);
    git(repo, &["checkout", "-b", "malformed"]);
    write(repo, "validation/tensile.pub", &format!("# keys\n\nuntrusted comment: key\n{}\nnot-base64!\n", signers[0].key_file_text()));
    git(repo, &["add", "validation/tensile.pub"]);
    git(repo, &["commit", "-m", "malformed key"]);
    git(repo, &["checkout", "main"]);
    write(repo, "validation/tensile.pub", &format!("{main_keys}{}\n", signers[3].key_file_text()));
    (dir, signers)
}

macro_rules! signed_cases {
    ($( $name:ident: ($trust_ref:expr, $signer:expr, $status:pat) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (dir, signers) = repo_and_signers();
                let keys = read_trusted_keys(dir.path(), $trust_ref).unwrap();
                let signature = signers[$signer].sign(RECEIPT);
                assert!(matches!(verify_receipt(&keys, RECEIPT, Some(&signature)), $status));
            }
        )+
    };
}

signed_cases! {
    main_first_key_is_trusted: (None, 0, SignatureStatus::Valid),
    main_second_key_is_trusted: (None, 1, SignatureStatus::Valid),
    branch_key_is_not_trusted_by_default: (None, 2, SignatureStatus::UntrustedKey),
    branch_key_is_trusted_when_ref_is_selected: (Some("judged"), 2, SignatureStatus::Valid),
    uncommitted_key_is_not_trusted: (None, 3, SignatureStatus::UntrustedKey),
    absent_key_file_trusts_no_key: (Some("no-keys"), 0, SignatureStatus::UntrustedKey),
}

macro_rules! error_cases {
    ($( $name:ident: ($trust_ref:expr, $error:pat) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let (dir, _) = repo_and_signers();
                assert!(matches!(read_trusted_keys(dir.path(), $trust_ref), Err($error)));
            }
        )+
    };
}

error_cases! {
    unknown_ref_is_a_read_error: (Some("no-such-ref"), SignatureError::Read(_)),
    malformed_key_reports_its_one_based_line: (Some("malformed"), SignatureError::KeyFile { line: 5, .. }),
}
