use std::path::Path;

use serde_json::{json, Value};
use tempfile::tempdir;

use super::{base_receipt_at, fixture_receipt, ProofError};
use crate::test_repo::{git, repo_with, write};
use crate::receipt::{seal_full_receipt_built, FullReceipt, Reach, Verdict};
use crate::{check_key, current_platform, CoverEntry, EntryContent, ReceiptKey};

const CHECK: &str = "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n";

/// The base commit's one receipt of `app`: its verdict, its platform (`None`: this one's), and whether it is a
/// reach receipt.
struct Held {
    verdict: Verdict,
    platform: Option<&'static str>,
    reach: bool,
}

/// What `base_receipt_at` should give.
#[derive(Debug)]
enum Want {
    Found,
    Nothing,
    NoSuchCommit,
}

/// The base commit: the check, its code and `held` sealed and signed as a full receipt with one skipped name; then one
/// more commit on top, so the base is `HEAD~1`. Gives the check, its key and the receipt's id and file text.
fn base_repo(repo: &Path, held: Option<&Held>) -> (checks::Check, ReceiptKey, Option<(String, String)>) {
    repo_with(repo, &[("jin.toml", CHECK), ("src/main.txt", "app\n")]);
    let files = [checks::CheckFile { path: "jin.toml".into(), text: CHECK.into() }];
    let read = checks::read_checks(&files, &|_| true);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::file(false, b"app\n".to_vec()),
    }];
    let key = check_key(&covered, &read.checks[0], &files).unwrap();
    let text = held.map(|held| {
        let platform = held.platform.map_or_else(current_platform, String::from);
        let mut receipt = fixture_receipt("app", &key.code, &platform, 1_000, held.verdict);
        receipt.check.definition_hash = key.definition.clone();
        if held.reach {
            receipt.selection = "reach".into();
            receipt.reach = Some(Reach {
                base: "b45e".into(),
                tests: vec!["src".into()],
                base_receipt: json!({}),
                completeness: Vec::new(),
            });
        }
        let full = FullReceipt {
            receipt,
            numbers: Vec::new(),
            reproduces: None,
            replaces: Vec::new(),
            settles: Vec::new(),
            skipped_tests: vec!["tests::skipped_one".into()],
            not_counted: false,
        };
        let sealed = seal_full_receipt_built(full, "fixture-build").unwrap();
        write(repo, &format!("validation/jin/app/{}.json", sealed.receipt.id), &sealed.text);
        git(repo, &["add", "--all"]);
        git(repo, &["commit", "-m", "receipt"]);
        (sealed.receipt.id, sealed.text)
    });
    write(repo, "README", "later\n");
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "later"]);
    (read.checks[0].clone(), key, text)
}

/// A row: case, the base's receipt, the definition hash asked (`None`: the check's own), rev, wanted.
type Row = (&'static str, Option<Held>, Option<&'static str>, &'static str, Want);

#[test]
fn base_receipt_at_rows() {
    let here = |verdict| Some(Held { verdict, platform: None, reach: false });
    let rows: Vec<Row> = vec![
        ("proven, same definition, this platform", here(Verdict::Proven), None, "HEAD~1", Want::Found),
        ("failed", here(Verdict::Failed), None, "HEAD~1", Want::Nothing),
        ("another definition hash", here(Verdict::Proven), Some("0ther"), "HEAD~1", Want::Nothing),
        ("no receipt", None, None, "HEAD~1", Want::Nothing),
        (
            "another platform's receipt only",
            Some(Held { verdict: Verdict::Proven, platform: Some("plan9-mips"), reach: false }),
            None,
            "HEAD~1",
            Want::Nothing,
        ),
        (
            "a reach receipt as the only receipt",
            Some(Held { verdict: Verdict::Proven, platform: None, reach: true }),
            None,
            "HEAD~1",
            Want::Nothing,
        ),
        ("unknown rev", here(Verdict::Proven), None, "no-such-rev", Want::NoSuchCommit),
    ];
    for (case, held, definition, rev, want) in rows {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        let (check, key, sealed) = base_repo(repo, held.as_ref());
        let result = base_receipt_at(repo, rev, &check, definition.unwrap_or(&key.definition), &|_| vec![]);
        match want {
            Want::Found => {
                let reach = result.unwrap().unwrap_or_else(|| panic!("{case}: no base receipt"));
                let (id, text) = sealed.unwrap();
                let base = git(repo, &["rev-parse", "HEAD~1"]);
                assert_eq!(base.len(), 40, "{case}");
                assert_eq!(reach.base, base, "{case}");
                assert!(reach.tests.is_empty(), "{case}");
                assert_eq!(reach.base_receipt, serde_json::from_str::<Value>(&text).unwrap(), "{case}");
                assert_eq!(reach.base_receipt["id"], json!(id), "{case}");
                assert_eq!(reach.base_receipt["tests"]["skipped_names"], json!(["tests::skipped_one"]), "{case}");
            }
            Want::Nothing => assert_eq!(result, Ok(None), "{case}"),
            Want::NoSuchCommit => assert_eq!(result, Err(ProofError::NoSuchCommit("no-such-rev".into())), "{case}"),
        }
    }
}
