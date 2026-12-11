use std::path::Path;

use serde_json::json;
use tempfile::tempdir;

use super::{fixture_receipt, proof_at_commit_local};
use crate::receipt::{seal_full_receipt_built, seal_receipt_built, FullReceipt, Receipt, RunScope, Verdict};
use crate::store::{open_store_mode, publish_fixture, ReceiptsMode};
use crate::test_names::test_list_hash;
use crate::test_repo::{git, repo_with, write};
use crate::{check_key, CoverEntry, EntryContent, Narrowing, SealedReceipt};

fn setup(repo: &Path) -> crate::ReceiptKey {
    let text = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n".to_owned();
    repo_with(repo, &[("jin.toml", &text), ("src/main.txt", "app\n")]);
    let files = [checks::CheckFile { path: "jin.toml".into(), text }];
    let read = checks::read_checks(&files, &|_| true);
    let covered = [CoverEntry { path: "src/main.txt".into(), content: EntryContent::file(false, b"app\n".to_vec()) }];
    check_key(&covered, &read.checks[0], &files).unwrap()
}

fn made(code: &str, definition: &str, started_ms: u64, verdict: Verdict) -> Receipt {
    let mut receipt = fixture_receipt("app", code, "linux-x86_64", started_ms, verdict);
    receipt.check.definition_hash = definition.into();
    receipt.tests.list = test_list_hash(&[]);
    receipt
}

fn keep(repo: &Path, sealed: &SealedReceipt) -> (crate::Store, String) {
    let mut store = open_store_mode(repo, ReceiptsMode::Local { ccjin: "0.5.8".into() }).unwrap();
    let (kept, _) = publish_fixture(&mut store, sealed, &[], RunScope::Whole, b"", &json!({})).unwrap();
    (store, kept.receipt.id)
}

#[test]
fn store_receipts_join_the_commit_under_its_key() {
    let rows = ["store receipt of another key", "store receipt replaces the commit's failure"];
    for name in rows {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        let key = setup(repo);
        let (store, expected) = if name == rows[0] {
            let other = seal_receipt_built(made("0ther", &key.definition, 1_000, Verdict::Proven), "fixture-build");
            (keep(repo, &other).0, None)
        } else {
            let failed = seal_receipt_built(made(&key.code, &key.definition, 2_000, Verdict::Failed), "fixture-build");
            write(repo, &format!("validation/jin/app/{}.json", failed.receipt.id), &failed.text);
            git(repo, &["add", "--all"]);
            git(repo, &["commit", "-m", "receipt"]);
            let full = FullReceipt {
                receipt: made(&key.code, &key.definition, 1_000, Verdict::Proven),
                replaces: vec![failed.receipt.id.clone()],
                ..Default::default()
            };
            let (store, id) = keep(repo, &seal_full_receipt_built(full, "fixture-build").unwrap());
            (store, Some(id))
        };
        let result = proof_at_commit_local(repo, "HEAD", &|_| vec![], &Narrowing::default(), &store).unwrap();
        assert_eq!(result.proof.checks.len(), 1, "{name}");
        assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| r.id.clone()), expected, "{name}");
        assert_eq!(result.local, [expected.is_some()], "{name}");
    }
}
