use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{
    seal_full_receipt, FullReceipt, ReceiptFileError, RunScope, SealedReceipt, Verdict, RECEIPT_TEXT_PARSES,
};

use super::{save_index, stamp_of, test_reach_receipt, update_index, RefusedCopy, StoreIndex};

fn put(folder: &Path, sealed: &SealedReceipt, scope: Option<&str>) {
    fs::create_dir_all(folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    if let Some(scope) = scope {
        fs::write(folder.join(format!("{}.scope", sealed.receipt.id)), scope).unwrap();
    }
}

/// Receipt `n` of check `unit` from `test_receipt`, sealed again naming `replaces`.
fn naming(n: u64, replaces: &[&str]) -> SealedReceipt {
    let (plain, _) = test_receipt("unit", "linux-x86_64", n, Verdict::Proven, &["a"]);
    let replaces = replaces.iter().map(|id| (*id).to_owned()).collect();
    seal_full_receipt(FullReceipt {
        receipt: plain.receipt, numbers: vec![], reproduces: None, replaces, settles: vec![], skipped_tests: vec![], not_counted: false,
    })
    .unwrap()
}

fn seen(index: &StoreIndex) -> Vec<(String, bool)> {
    index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.in_directory)).collect()
}

#[test]
fn directory_and_store_receipts_are_both_known_once_each() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let shared = naming(1, &["0000000000000001"]);
    let local = naming(2, &["0000000000000002"]);
    put(&repo.path().join("validation/jin/unit"), &shared, None);
    put(&base.join("receipts/unit"), &shared, Some("\"whole\""));
    put(&base.join("receipts/unit"), &local, Some("\"failed\""));

    let (index, save) = update_index(repo.path(), &base, None, false);
    assert!(save);
    assert_eq!(index.version, 4);
    let seen: Vec<_> =
        index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.scope, stored.in_directory)).collect();
    assert_eq!(
        seen,
        vec![(shared.receipt.id.clone(), RunScope::Whole, true), (local.receipt.id.clone(), RunScope::Failed, false)]
    );
    assert_eq!(
        index.replaces,
        BTreeMap::from([
            (shared.receipt.id.clone(), vec!["0000000000000001".to_owned()]),
            (local.receipt.id.clone(), vec!["0000000000000002".to_owned()]),
        ])
    );
}

#[cfg(unix)]
#[test]
fn a_store_only_receipts_replaces_survive_an_update_that_keeps_the_store_part() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let directory = repo.path().join("validation/jin/unit");
    let (first, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (second, _) = test_receipt("unit", "linux-x86_64", 4, Verdict::Proven, &["a"]);
    put(&directory, &first, None);
    put(&directory, &second, None);
    let local = naming(2, &["0000000000000009"]);
    put(&base.join("receipts/unit"), &local, Some("\"whole\""));
    let (built, _) = update_index(repo.path(), &base, None, false);
    let mut previous = settled(built);
    previous.files.reverse();
    previous.receipts[..2].reverse();
    fs::remove_file(base.join(format!("receipts/unit/{}.json", local.receipt.id))).unwrap();

    let before = RECEIPT_TEXT_PARSES.with(|count| count.get());
    let (index, save) = update_index(repo.path(), &base, Some(previous), false);
    assert_eq!(RECEIPT_TEXT_PARSES.with(|count| count.get()) - before, 0, "nothing read again");
    assert!(save);
    assert_eq!(seen(&index).last(), Some(&(local.receipt.id.clone(), false)));
    assert_eq!(index.replaces, BTreeMap::from([(local.receipt.id.clone(), vec!["0000000000000009".to_owned()])]));
}

#[test]
fn a_directory_file_that_is_not_a_receipt_is_kept_with_why() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("bad.json"), "nope").unwrap();
    let (index, _) = update_index(repo.path(), &repo.path().join(".jin"), None, false);
    assert!(index.receipts.is_empty());
    let outcomes: Vec<_> = index.files.iter().map(|file| (file.path.clone(), file.outcome.clone())).collect();
    let bad = folder.join("bad.json");
    assert_eq!(outcomes, vec![(bad.clone(), Err(ReceiptFileError::NotJson { path: bad }))]);
}

#[test]
fn a_reach_receipt_in_the_directory_is_indexed_as_reach() {
    let repo = TempDir::new().unwrap();
    let (plain, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let reach = test_reach_receipt(&plain, "b45e");
    put(&repo.path().join("validation/jin/unit"), &reach, None);

    let (index, _) = update_index(repo.path(), &repo.path().join(".jin"), None, false);
    let seen: Vec<_> =
        index.receipts.iter().map(|stored| (stored.receipt.id.clone(), stored.scope, stored.in_directory)).collect();
    assert_eq!(seen, vec![(reach.receipt.id.clone(), RunScope::Reach, true)]);
}

#[test]
fn a_store_copy_that_is_not_a_receipt_is_kept_whether_or_not_the_directory_has_its_twin() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let (shared, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    put(&repo.path().join("validation/jin/unit"), &shared, None);
    let folder = base.join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    let twin = folder.join(format!("{}.json", shared.receipt.id));
    let alone = folder.join("0000000000000000.json");
    fs::write(&twin, "{ torn").unwrap();
    fs::write(&alone, "nope").unwrap();

    let (index, _) = update_index(repo.path(), &base, None, false);
    assert_eq!(seen(&index), vec![(shared.receipt.id.clone(), true)]);
    assert!(index.files.iter().all(|file| file.outcome.is_ok()));
    let mut expected = vec![
        RefusedCopy {
            check_folder: "unit".into(),
            id: shared.receipt.id.clone(),
            error: ReceiptFileError::NotJson { path: twin },
        },
        RefusedCopy {
            check_folder: "unit".into(),
            id: "0000000000000000".into(),
            error: ReceiptFileError::NotJson { path: alone },
        },
    ];
    expected.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(index.refused_copies, expected);
}

#[test]
fn a_reload_reads_the_store_copies_again_only_when_the_directory_changed_or_the_caller_wrote() {
    // Each row: case, whether a store receipt is added, whether a directory receipt is added, `wrote`, receipt texts
    // parsed, whether it must be saved. On unix an unchanged directory file is kept unread by its stamp; elsewhere
    // there is no stamp (`stamp_of`), so every directory file is read again, the directory part counts as changed, and
    // the store's copies are read again with it. An update that saves reads the directory's changed files a second
    // time, after the clock; one whose entries are unchanged saves nothing.
    let rows = if cfg!(unix) {
        [
            ("nothing changed", false, false, false, 0, false),
            // The store's two copies.
            ("the caller wrote", true, false, true, 2, true),
            // The added directory file before and after the clock, and the store's two copies.
            ("a directory receipt added", true, true, false, 4, true),
        ]
    } else {
        [
            // The directory file, then the store's copy.
            ("nothing changed", false, false, false, 2, false),
            // The directory file, the store's two copies, the directory file again after the clock.
            ("the caller wrote", true, false, true, 4, true),
            // The two directory files, the store's two copies, the two directory files again after the clock.
            ("a directory receipt added", true, true, false, 6, true),
        ]
    };
    for (case, add_local, add_shared, wrote, parses, must_save) in rows {
        let repo = TempDir::new().unwrap();
        let base = repo.path().join(".jin");
        let directory = repo.path().join("validation/jin/unit");
        let (shared, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
        let (local, _) = test_receipt("unit", "linux-x86_64", 2, Verdict::Failed, &["a"]);
        put(&directory, &shared, None);
        put(&base.join("receipts/unit"), &local, Some("\"failed\""));
        let (previous, _) = update_index(repo.path(), &base, None, false);
        let previous = settled(previous);
        save_index(&base, &previous).unwrap();
        let saved = fs::read(base.join("index.json")).unwrap();
        // Taking the clock would make `tmp/` again.
        fs::remove_dir(base.join("tmp")).unwrap();

        let (added_local, _) = test_receipt("unit", "linux-x86_64", 3, Verdict::Failed, &["a"]);
        if add_local {
            put(&base.join("receipts/unit"), &added_local, Some("\"failed\""));
        }
        let (added_shared, _) = test_receipt("unit", "linux-x86_64", 4, Verdict::Proven, &["a"]);
        if add_shared {
            put(&directory, &added_shared, None);
        }
        let before = RECEIPT_TEXT_PARSES.with(|count| count.get());
        let (index, save) = update_index(repo.path(), &base, Some(previous.clone()), wrote);
        assert_eq!(RECEIPT_TEXT_PARSES.with(|count| count.get()) - before, parses, "{case}");
        assert_eq!(save, must_save, "{case}");

        // Each group in path order, which is id order: the directory's, then the store's own.
        let mut in_directory = vec![(shared.receipt.id.clone(), true)];
        if add_shared {
            in_directory.push((added_shared.receipt.id.clone(), true));
        }
        let mut store_only = vec![(local.receipt.id.clone(), false)];
        if add_local {
            store_only.push((added_local.receipt.id.clone(), false));
        }
        in_directory.sort();
        store_only.sort();
        in_directory.extend(store_only);
        assert_eq!(seen(&index), in_directory, "{case}");
        if !must_save {
            assert_eq!(index, previous, "{case}");
            assert_eq!(fs::read(base.join("index.json")).unwrap(), saved, "{case}: index.json written");
            assert!(!base.join("tmp").exists(), "{case}: the clock was taken");
        }
    }
}

#[test]
fn a_file_rewritten_in_the_clock_tick_of_the_build_time_is_read_again() {
    let repo = TempDir::new().unwrap();
    let base = repo.path().join(".jin");
    let folder = repo.path().join("validation/jin/unit");
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    put(&folder, &sealed, None);
    let path = folder.join(format!("{}.json", sealed.receipt.id));
    let (built, _) = update_index(repo.path(), &base, None, false);
    fs::write(&path, vec![b' '; sealed.text.len()]).unwrap();
    let rows = if cfg!(unix) {
        let edited = stamp_of(&path).unwrap();
        assert!(
            edited.ctime_ns >= built.built_at_ns.unwrap(),
            "an edit after the build is stamped at or after its time"
        );

        // On a clock whose tick holds both the build and the edit, the edit leaves the stamp the index kept, so the
        // kept stamp is made the edited file's own (its change time cannot be set back).
        let kept = |built_at| {
            let mut previous = built.clone();
            previous.files[0].stamp = Some(edited);
            previous.built_at_ns = Some(built_at);
            previous
        };
        vec![
            (
                "same tick",
                kept(edited.mtime_ns.min(edited.ctime_ns)),
                Err(ReceiptFileError::NotJson { path: path.clone() }),
            ),
            ("built after the edit", kept(edited.mtime_ns.max(edited.ctime_ns) + 1), Ok(sealed.receipt.id.clone())),
        ]
    } else {
        // Without a stamp the rewritten file is read again whatever the build time.
        vec![("no stamp", built.clone(), Err(ReceiptFileError::NotJson { path: path.clone() }))]
    };
    for (case, previous, outcome) in rows {
        let (index, _) = update_index(repo.path(), &base, Some(previous), false);
        assert_eq!(index.files[0].outcome, outcome, "{case}");
    }
}

/// `index` built after every stamp it holds, so no file is racy whatever the clock's tick.
fn settled(index: StoreIndex) -> StoreIndex {
    let latest = index.files.iter().filter_map(|file| file.stamp).map(|stamp| stamp.mtime_ns.max(stamp.ctime_ns)).max();
    StoreIndex { built_at_ns: latest.map(|latest| latest + 1), ..index }
}
