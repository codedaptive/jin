use std::fs;

use tempfile::tempdir;

use super::{fixture_receipt, proof_at_commit};
use crate::git::test_repo::{git, repo_with, write};
use crate::receipt::{seal_receipt, Verdict};
use crate::signature::test_signer::TestSigner;
use crate::{check_definition_hash_with, check_key, code_hash, CoverEntry, CoverRules, EntryContent};

const ROOT_CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";
const PKG_CHECK: &str = "[[check]]\nid = \"lib\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

#[test]
fn signed_check_counts_only_a_receipt_signed_by_main() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let signer = TestSigner::new();
    let text = format!("{ROOT_CHECK}signed = true\n");
    repo_with(repo, &[("tensile.toml", &text), ("src/main.txt", "app\n"),
        ("validation/tensile.pub", &signer.key_file_text())]);
    let files = [checks::CheckFile { path: "tensile.toml".into(), text }];
    let read = checks::read_checks(&files, &|_| true);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let covered = [CoverEntry { path: "src/main.txt".into(), content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() } }];
    let key = check_key(&covered, &read.checks[0], &files).unwrap();
    let mut receipt = fixture_receipt("app", &key.code, "linux", 100, Verdict::Proven);
    receipt.check.definition_hash = key.definition;
    let sealed = seal_receipt(receipt);
    let path = format!("validation/tensile/app/{}.json", sealed.receipt.id);
    write(repo, &path, &sealed.text);
    for signed in [false, true] {
        if signed {
            fs::write(repo.join(format!("{path}.minisig")), signer.sign(sealed.text.as_bytes())).unwrap();
        }
        git(repo, &["add", "--all"]);
        git(repo, &["commit", "-m", "receipt"]);
        let proof = proof_at_commit(repo, "HEAD", &|_| vec![]).unwrap();
        assert_eq!(proof.checks.len(), 1);
        assert_eq!(proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()),
            if signed { Some(sealed.receipt.id.as_str()) } else { None }, "signed={signed}");
    }
}

#[test]
fn two_check_files_one_check_proven_one_not() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    repo_with(
        repo,
        &[
            ("tensile.toml", ROOT_CHECK),
            ("src/main.txt", "app\n"),
            ("pkg/tensile.toml", PKG_CHECK),
            ("pkg/src/lib.txt", "lib\n"),
        ],
    );
    let files = [
        checks::CheckFile { path: "pkg/tensile.toml".into(), text: PKG_CHECK.into() },
        checks::CheckFile { path: "tensile.toml".into(), text: ROOT_CHECK.into() },
    ];
    let read = checks::read_checks(&files, &|_| true);
    let app = read.checks.iter().find(|check| check.id == "app").unwrap();
    // `app` covers `src` beside the root check file: of the committed files, only `src/main.txt`.
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() },
    }];
    let key = check_key(&covered, app, &files).unwrap();
    let mut receipt = fixture_receipt("app", &key.code, "linux", 100, Verdict::Proven);
    receipt.check.definition_hash = key.definition.clone();
    let sealed = seal_receipt(receipt);
    write(repo, &format!("validation/tensile/app/{}.json", sealed.receipt.id), &sealed.text);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "proof"]);

    let proof = proof_at_commit(repo, "HEAD", &|_| vec![]).unwrap();
    assert_eq!(proof.commit, git(repo, &["rev-parse", "HEAD"]));
    assert!(proof.has_check_file);
    assert!(proof.problems.is_empty(), "{:?}", proof.problems);
    assert!(proof.refused.is_empty(), "{:?}", proof.refused);
    // Check files are read sorted by path: `pkg/tensile.toml` before `tensile.toml`.
    let ids: Vec<&str> = proof.checks.iter().map(|check| check.check.as_str()).collect();
    assert_eq!(ids, ["lib", "app"]);
    assert_eq!(proof.checks[0].receipt, None);
    assert_eq!(proof.checks[1].key, key);
    assert_eq!(proof.checks[1].receipt.as_ref().map(|r| r.id.as_str()), Some(sealed.receipt.id.as_str()));
}

#[test]
fn results_file_inside_cover_does_not_change_proof_key() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let check_text = "[[check]]\nid = \"app\"\nrun = \"junit-run\"\nrunner = \"junit\"\ncovers = [\"src\"]\nresults = \"src/report.xml\"\n";
    repo_with(repo, &[("tensile.toml", check_text), ("src/main.txt", "app\n"), ("src/report.xml", "<testsuite/>\n")]);
    let files = [checks::CheckFile { path: "tensile.toml".into(), text: check_text.into() }];
    let read = checks::read_checks(&files, &|path| repo.join(path).is_file());
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() },
    }];
    let code = code_hash(&covered, &CoverRules::default());
    let mut receipt = fixture_receipt("app", &code, "linux", 100, Verdict::Proven);
    receipt.check.definition_hash = check_definition_hash_with(&read.checks[0], &files);
    let sealed = seal_receipt(receipt);
    write(repo, &format!("validation/tensile/app/{}.json", sealed.receipt.id), &sealed.text);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "proof"]);

    let proof = proof_at_commit(repo, "HEAD", &|_| vec![]).unwrap();
    assert!(proof.problems.is_empty(), "{:?}", proof.problems);
    assert_eq!(proof.checks.len(), 1);
    assert_eq!(proof.checks[0].check, "app");
    assert_eq!(proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()), Some(sealed.receipt.id.as_str()));
    assert_eq!(proof.checks[0].key.code, code);
}

#[test]
fn package_cover_receipt_is_proven_at_its_commit() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let check_text = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = \"package\"\n";
    let covered = [
        ("Cargo.lock", "lock\n"),
        ("app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\ncore = { path = \"../core\" }\n"),
        ("app/src/main.rs", "fn main() {}\n"),
        ("app/tensile.toml", check_text),
        ("core/Cargo.toml", "[package]\nname = \"core\"\n"),
        ("core/src/lib.rs", "pub fn core() {}\n"),
    ];
    let files = [covered.as_slice(), &[("README.md", "readme\n"), ("other/notes.txt", "before\n")]].concat();
    repo_with(repo, &files);
    let check_files = [checks::CheckFile { path: "app/tensile.toml".into(), text: check_text.into() }];
    let read = checks::read_checks(&check_files, &|_| true);
    let entries: Vec<CoverEntry> = covered.iter().map(|(path, text)| CoverEntry {
        path: (*path).into(),
        content: EntryContent::File { executable: false, bytes: text.as_bytes().to_vec() },
    }).collect();
    let key = check_key(&entries, &read.checks[0], &check_files).unwrap();
    let mut receipt = fixture_receipt("app", &key.code, "linux", 100, Verdict::Proven);
    receipt.check.definition_hash = key.definition.clone();
    let sealed = seal_receipt(receipt);
    write(repo, &format!("validation/tensile/app/{}.json", sealed.receipt.id), &sealed.text);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "proof"]);

    for change_outside in [false, true] {
        if change_outside {
            write(repo, "other/notes.txt", "after\n");
            git(repo, &["add", "--all"]);
            git(repo, &["commit", "-m", "outside package"]);
        }
        let proof = proof_at_commit(repo, "HEAD", &|_| vec![]).unwrap();
        assert!(proof.problems.is_empty(), "{:?}", proof.problems);
        assert!(proof.refused.is_empty(), "{:?}", proof.refused);
        assert_eq!(proof.checks.len(), 1);
        assert_eq!(proof.checks[0].check, "app");
        assert_eq!(proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()), Some(sealed.receipt.id.as_str()));
        assert_eq!(proof.checks[0].key, key);
    }
}

#[test]
fn unresolvable_package_cover_names_the_check_place() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let check_text = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = \"package\"\npackage = \"gone\"\n";
    let files = [checks::CheckFile { path: "pkg/tensile.toml".into(), text: check_text.into() }];
    assert!(checks::read_checks(&files, &|_| true).problems.is_empty());
    repo_with(repo, &[("pkg/tensile.toml", check_text), ("Cargo.toml", "[package]\nname = \"app\"\n")]);

    assert_eq!(
        proof_at_commit(repo, "HEAD", &|_| vec![]).map(|_| ()),
        Err(super::ProofError::Package(super::PackageProblem {
            file: "pkg/tensile.toml".into(),
            line: 2,
            col: 6,
            why: "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also".into(),
        }))
    );
}
