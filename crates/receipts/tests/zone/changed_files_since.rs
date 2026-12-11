use std::fs;

use receipts::{
    code_hash_of_digests, commit_entries, file_digests, open_store, read_receipt_file, seal_receipt, ChangeKind,
    ChangedFiles, CoverEntry, CoverRules, EntryContent, FileChange, RunScope, Verdict,
};
use serde_json::json;
use tempfile::tempdir;

use crate::git_support::{commit, git, init, write};
use crate::store::publish_fixture;
use crate::support::receipt;

fn changed_files_case(clean: bool, missing_commit: bool, remove_sidecar: bool, wrong_hash: bool, extra_changes: bool, legacy: bool, expected: ChangedFiles) {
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
    receipt.code.files = before.clone();
    receipt.code.clean = Some(clean);
    receipt.code.commit = Some(if missing_commit { "0123456789abcdef0123456789abcdef01234567".into() } else { head });
    let sealed = seal_receipt(receipt);
    assert_eq!(sealed.receipt.code.files, before);

    let mut store = open_store(repo).unwrap();
    let (published, _) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!({})).unwrap();
    assert_eq!(published.receipt.code.files, before);
    let id = published.receipt.id.clone();
    let indexed = store.receipt(&id).unwrap().receipt;
    assert!(indexed.code.files.is_empty());
    let given = if legacy {
        read_receipt_file(&repo.join(".jin/receipts/unit").join(format!("{id}.json"))).unwrap()
    } else {
        indexed
    };
    if remove_sidecar {
        drop(store);
        fs::remove_file(repo.join(".jin/digests").join(format!("{id}.json"))).unwrap();
        store = open_store(repo).unwrap();
    }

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
    assert_eq!(store.changed_files_since(&given, Some(&under), &now, &rules), expected);
}

macro_rules! case {
    ($name:ident, $clean:expr, $missing:expr, $remove:expr, $wrong:expr, $extra:expr, $legacy:expr, $expected:expr) => {
        #[test]
        fn $name() {
            changed_files_case($clean, $missing, $remove, $wrong, $extra, $legacy, $expected);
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
