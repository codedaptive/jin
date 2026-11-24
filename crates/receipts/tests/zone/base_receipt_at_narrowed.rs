use serde_json::json;
use tempfile::tempdir;

use receipts::{base_receipt_at_narrowed, check_key, current_platform, seal_receipt, seal_receipt_built, CoverEntry, EntryContent, Narrowing, RunScope, Verdict};
use crate::git_support::{commit, git, write};
use crate::support::receipt;

const CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

/// Which of the base's two proven receipts the narrowing should carry.
#[derive(Debug)]
enum Want {
    Signed,
    Unsigned,
    Nothing,
}

#[test]
fn base_receipt_at_narrowed_rows() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init"]);
    write(repo, "tensile.toml", CHECK);
    write(repo, "src/main.txt", "app\n");
    commit(repo, "initial");
    let files = [checks::CheckFile { path: "tensile.toml".into(), text: CHECK.into() }];
    let check = checks::read_checks(&files, &|_| true).checks[0].clone();
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() },
    }];
    let key = check_key(&covered, &check, &files).unwrap();
    let proven = |started_ms| {
        let mut receipt = receipt(RunScope::Whole, &current_platform(), started_ms, Verdict::Proven).0.receipt;
        receipt.check.id = "app".into();
        receipt.code.before = key.code.clone();
        receipt.code.after = key.code.clone();
        receipt.check.definition_hash = key.definition.clone();
        receipt
    };
    // The older receipt is signed by build `ci`; the newer one carries no build and no signature.
    let signed = seal_receipt_built(proven(1_000), "ci");
    let unsigned = seal_receipt(proven(2_000));
    for sealed in [&signed, &unsigned] {
        write(repo, &format!("validation/tensile/app/{}.json", sealed.receipt.id), &sealed.text);
    }
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "receipts"]);
    write(repo, "README", "later\n");
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "later"]);
    let signing = Narrowing { require_signature: true, ..Default::default() };
    let rows = [
        ("no build rule: the newer governs", Narrowing::default(), Want::Unsigned),
        ("require_signature: the signed one governs", signing, Want::Signed),
        ("another build: none", Narrowing { build: Some("other".into()), ..Default::default() }, Want::Nothing),
    ];
    for (case, narrowing, want) in rows {
        let reach = base_receipt_at_narrowed(repo, "HEAD~1", &check, &key.definition, &|_| vec![], &narrowing).unwrap();
        let id = match want {
            Want::Signed => Some(json!(signed.receipt.id)),
            Want::Unsigned => Some(json!(unsigned.receipt.id)),
            Want::Nothing => None,
        };
        assert_eq!(reach.map(|reach| reach.base_receipt["id"].clone()), id, "{case}");
    }
}
