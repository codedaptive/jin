use std::collections::BTreeMap;
use std::fs;

use receipts::{
    code_hash_of_digests, commit_entries, file_digests, open_store, read_receipt_file, seal_receipt, ChangeKind,
    ChangedFiles, CoverEntry, CoverRules, EntryContent, FileChange, RunScope, SealedReceipt, Verdict,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tempfile::tempdir;

use crate::git_support::{commit, git, init, write};
use crate::store::publish_fixture;
use crate::support::receipt;

fn old_receipt(mut sealed: SealedReceipt, files: &BTreeMap<String, String>) -> SealedReceipt {
    let mut value: Value = serde_json::from_str(&sealed.text).unwrap();
    value["code"]["files"] = serde_json::to_value(files).unwrap();
    let object = value.as_object_mut().unwrap();
    object.remove("id");
    object.remove("signature");
    sealed.receipt.id = format!("{:x}", Sha256::digest(serde_json::to_vec(&value).unwrap()))[..16].to_owned();
    value["id"] = json!(sealed.receipt.id);
    sealed.text = format!("{}\n", serde_json::to_string_pretty(&value).unwrap());
    sealed.receipt.code.files = files.clone();
    sealed
}

fn changed_files_case(clean: bool, missing_commit: bool, remove_sidecar: bool, wrong_hash: bool, extra_changes: bool, embedded: bool, expected: ChangedFiles) {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    init(repo);
    write(repo, "src/keep.txt", "keep\n");
    commit(repo, "two covered files");
    let head = git(repo, &["rev-parse", "HEAD"]);
    let under = vec!["src".to_owned()];
    let rules = CoverRules { ignore: vec!["src/ignored.txt".into()], also: vec![] };
    let before = file_digests(&commit_entries(repo, &head, Some(&under)).unwrap(), &rules);
    let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut receipt = sealed.receipt;
    receipt.code.before = if wrong_hash { "wrong-hash".into() } else { code_hash_of_digests(&before, &rules) };
    receipt.code.after = receipt.code.before.clone();
    receipt.code.files = Default::default();
    receipt.code.clean = Some(clean);
    receipt.code.commit = Some(if missing_commit { "0123456789abcdef0123456789abcdef01234567".into() } else { head });
    let mut store = open_store(repo).unwrap();
    let published = if embedded {
        let log = repo.join("run.log");
        fs::write(&log, b"").unwrap();
        let staged = store.stage_log_path(&log).unwrap();
        receipt.log = staged.log.clone();
        let legacy = old_receipt(seal_receipt(receipt), &before);
        store.publish_staged(&legacy, &names, scope, staged, &json!({})).unwrap();
        legacy
    } else {
        publish_fixture(&mut store, &seal_receipt(receipt), &names, scope, b"", &json!({})).unwrap().0
    };
    let id = published.receipt.id;
    let indexed = store.receipt(&id).unwrap().receipt;
    assert!(indexed.code.files.is_empty());
    let sidecar = repo.join(".jin/digests").join(format!("{id}.json"));
    match (embedded, remove_sidecar) {
        (true, true) if sidecar.exists() => fs::remove_file(&sidecar).unwrap(),
        (false, false) => fs::write(&sidecar, serde_json::to_vec(&before).unwrap()).unwrap(),
        _ => {}
    }
    assert_eq!(sidecar.exists(), !remove_sidecar);

    write(repo, "src/main.txt", "modified\n");
    if extra_changes {
        fs::remove_file(repo.join("src/keep.txt")).unwrap();
        write(repo, "src/added.txt", "added\n");
    }
    let entries: Vec<_> = ["src/added.txt", "src/keep.txt", "src/main.txt"].into_iter()
        .filter_map(|path| fs::read(repo.join(path)).ok().map(|bytes| CoverEntry {
            path: path.into(), content: EntryContent::file(false, bytes),
        })).collect();
    let now = file_digests(&entries, &rules);
    if embedded {
        let full = read_receipt_file(&repo.join(".jin/receipts/unit").join(format!("{id}.json"))).unwrap();
        assert_eq!(full.code.files, before);
        assert_eq!(store.changed_files_since(&full, Some(&under), &now, &rules), expected);
    }
    assert_eq!(store.changed_files_since(&indexed, Some(&under), &now, &rules), expected);
}

macro_rules! case {
    ($name:ident, $clean:expr, $missing:expr, $remove:expr, $wrong:expr, $extra:expr, $embedded:expr, $expected:expr) => {
        #[test]
        fn $name() {
            changed_files_case($clean, $missing, $remove, $wrong, $extra, $embedded, $expected);
        }
    };
}

case!(sidecar_names_uncommitted_edit, false, false, false, false, false, false,
    ChangedFiles::Named(vec![FileChange { path: "src/main.txt".into(), change: ChangeKind::Modified }]));
case!(clean_commit_names_uncommitted_edit, true, false, true, false, false, false,
    ChangedFiles::Named(vec![FileChange { path: "src/main.txt".into(), change: ChangeKind::Modified }]));
case!(clean_commit_names_sorted_added_modified_removed, true, false, true, false, true, false,
    ChangedFiles::Named(vec![
        FileChange { path: "src/added.txt".into(), change: ChangeKind::Added },
        FileChange { path: "src/keep.txt".into(), change: ChangeKind::Removed },
        FileChange { path: "src/main.txt".into(), change: ChangeKind::Modified },
    ]));
case!(dirty_receipt_without_sidecar_is_not_known, false, false, true, false, false, false, ChangedFiles::NotKnown);
case!(missing_commit_without_sidecar_is_not_known, true, true, true, false, false, false, ChangedFiles::NotKnown);
case!(commit_with_wrong_hash_is_not_known, true, false, true, true, false, false, ChangedFiles::NotKnown);
case!(receipt_files_name_edit_without_sidecar_or_clean_commit, false, false, true, false, false, true,
    ChangedFiles::Named(vec![FileChange { path: "src/main.txt".into(), change: ChangeKind::Modified }]));
