use tempfile::tempdir;

use super::{fixture_receipt, proof_at_commit};
use crate::git::test_repo::{git, repo_with, write};
use crate::receipt::{seal_receipt, Verdict};
use crate::{check_key, CoverEntry, EntryContent};

const ROOT_CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";
const PKG_CHECK: &str = "[[check]]\nid = \"lib\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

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
    let key = check_key(&covered, app).unwrap();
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
