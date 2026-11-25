use tempfile::tempdir;

use receipts::{base_receipt_at_narrowed, check_key, current_platform, seal_receipt, seal_receipt_built, CoverEntry, EntryContent, Narrowing, RunScope, Verdict};
use crate::git_support::{commit, git, write};
use crate::support::receipt;

const CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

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
    // At the first receipts commit the older receipt is signed by build `ci` and the newer one carries no build
    // and no signature; the next commit adds a still newer receipt signed by build `other`.
    let signed = seal_receipt_built(proven(1_000), "ci");
    let unsigned = seal_receipt(proven(2_000));
    let other = seal_receipt_built(proven(3_000), "other");
    for (sealed, message) in [(&signed, None), (&unsigned, Some("receipts")), (&other, Some("other build"))] {
        write(repo, &format!("validation/tensile/app/{}.json", sealed.receipt.id), &sealed.text);
        if let Some(message) = message {
            git(repo, &["add", "--all"]);
            git(repo, &["commit", "-m", message]);
        }
    }
    write(repo, "README", "later\n");
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "later"]);
    let other_id = Some(serde_json::Value::from(other.receipt.id.clone()));
    let rows = [
        ("newer unsigned shadows older signed", "HEAD~2", Narrowing::default(), None),
        ("newest of the asked build answers", "HEAD~1", Narrowing { build: Some("other".into()), ..Default::default() }, other_id),
        ("newer attempt of another build stands", "HEAD~1", Narrowing { build: Some("ci".into()), ..Default::default() }, None),
    ];
    for (case, base, narrowing, expected) in rows {
        let reach = base_receipt_at_narrowed(repo, base, &check, &key.definition, &|_| vec![], &narrowing).unwrap();
        assert_eq!(reach.map(|reach| reach.base_receipt["id"].clone()), expected, "{case}");
    }
}
