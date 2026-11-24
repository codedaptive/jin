use std::fs;

use tempfile::tempdir;

use super::{fixture_receipt, ProofError};
use crate::git::test_repo::{git, repo_with, write};
use crate::receipt::{seal_receipt, Reach, Verdict};
use crate::signature::test_signer::TestSigner;
use crate::{check_key, proof_at_commit_trusted, CoverEntry, EntryContent, Narrowing, SignatureError, SignatureStatus};

/// One commit holding one receipt of check `app` on its key, as a reach receipt when `reach`, judged with `reach_ok`
/// false.
fn trusted_case(signed_check: bool, signature: &str, trust: Option<&str>, no_main: bool, counts: bool, reach: bool) {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let main_signer = TestSigner::new();
    let branch_signer = TestSigner::new();
    let text = format!("[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\nsigned = {signed_check}\n");
    repo_with(repo, &[("tensile.toml", &text), ("src/main.txt", "app\n"),
        ("validation/tensile.pub", &main_signer.key_file_text())]);
    if no_main {
        git(repo, &["branch", "-m", "other"]);
    } else {
        git(repo, &["checkout", "-b", "judged"]);
        write(repo, "validation/tensile.pub", &format!("{}\n{}\n", main_signer.key_file_text(), branch_signer.key_file_text()));
    }
    let files = [checks::CheckFile { path: "tensile.toml".into(), text }];
    let read = checks::read_checks(&files, &|_| true);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let covered = [CoverEntry { path: "src/main.txt".into(), content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() } }];
    let key = check_key(&covered, &read.checks[0], &files).unwrap();
    let mut receipt = fixture_receipt("app", &key.code, "linux-x86_64", 1_000, Verdict::Proven);
    receipt.check.definition_hash = key.definition;
    if reach {
        receipt.selection = "reach".into();
        receipt.reach = Some(Reach { base: "b45e".into(), tests: vec!["src".into()], base_receipt: serde_json::json!({}) });
    }
    let sealed = seal_receipt(receipt);
    let path = format!("validation/tensile/app/{}.json", sealed.receipt.id);
    write(repo, &path, &sealed.text);
    let sig = match signature {
        "main" => Some(main_signer.sign(sealed.text.as_bytes())),
        "branch" => Some(branch_signer.sign(sealed.text.as_bytes())),
        "bad" => Some(main_signer.sign(b"other bytes")),
        "unsigned" => None,
        _ => unreachable!(),
    };
    if let Some(sig) = sig {
        fs::write(repo.join(format!("{path}.minisig")), sig).unwrap();
    }
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "receipt"]);
    let narrowing = Narrowing {
        here: None,
        max_age_ms: None,
        now_ms: 61_000,
        reach_ok: false,
        build: None,
        require_signature: false,
    };
    let result = proof_at_commit_trusted(repo, "HEAD", &|_| vec![], &narrowing, trust);
    if trust == Some("no-such-ref") {
        assert!(matches!(result, Err(ProofError::Signature(SignatureError::Read(_)))));
        return;
    }
    let result = result.unwrap();
    assert_eq!(result.proof.checks.len(), 1);
    assert_eq!(result.standings.len(), 1);
    assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()),
        if counts { Some(sealed.receipt.id.as_str()) } else { None });
    let standing = &result.standings[0];
    // Without `reach_ok` a reach receipt is not a candidate at all, so nothing stands.
    assert_eq!(standing.standing.receipt.as_ref().map(|a| a.receipt.id.as_str()),
        if reach { None } else { Some(sealed.receipt.id.as_str()) });
    assert_eq!(standing.standing.counts, counts);
    if signed_check {
        match signature {
            "bad" => assert!(matches!(standing.signature, Some(SignatureStatus::Bad(_)))),
            "unsigned" => assert_eq!(standing.signature, Some(SignatureStatus::Unsigned)),
            "branch" if trust.is_none() => assert_eq!(standing.signature, Some(SignatureStatus::UntrustedKey)),
            _ => assert_eq!(standing.signature, Some(SignatureStatus::Valid)),
        }
    }
}

macro_rules! trusted_cases {
    ($( $name:ident: ($signed:expr, $signature:expr, $trust:expr, $no_main:expr, $counts:expr, $reach:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { trusted_case($signed, $signature, $trust, $no_main, $counts, $reach); })+
    };
}

trusted_cases! {
    main_key_counts: (true, "main", None, false, true, false),
    unsigned_does_not_count: (true, "unsigned", None, false, false, false),
    judged_key_is_not_trusted: (true, "branch", None, false, false, false),
    selected_branch_key_counts: (true, "branch", Some("judged"), false, true, false),
    bad_signature_does_not_count: (true, "bad", None, false, false, false),
    unsigned_check_still_counts: (false, "unsigned", None, false, true, false),
    unsigned_check_needs_no_main: (false, "unsigned", None, true, true, false),
    missing_trust_ref_is_an_error: (true, "main", Some("no-such-ref"), false, false, false),
    reach_receipt_is_not_the_checks_receipt: (false, "unsigned", None, false, false, true),
}
