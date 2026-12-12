use std::cell::{Cell, RefCell};

use checks::{Check, Cover, Kind};
use receipts::{
    code_hash, ChangeKind, ChangedFiles, CodePart, CoverEntry, CoverRules, EntryContent, FileChange, Outcome, Receipt, ReceiptFileError,
    RunScope, StoredReceipt,
};

use super::check_changed::check_changed;
use super::StatusReads;
use crate::report::{CheckReport, Verdict};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

fn receipt(id: &str, before: &str) -> StoredReceipt {
    let receipt = Receipt {
        id: id.into(),
        platform: "macos-aarch64".into(),
        code: CodePart { before: before.into(), ..Default::default() },
        outcome: Outcome { verdict: receipts::Verdict::Failed, reason: String::new(), exit_code: Some(1) },
        ..Default::default()
    };
    StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true }
}

#[test]
fn check_changed_digests_only_the_covered_subset_of_a_stale_receipt() {
    let check =
        Check::new("unit".into(), "jin.toml".into(), vec!["make".into()], Kind::Test, Cover::Paths(vec!["src".into()]));
    let folder =
        [file("README.md", b"readme"), file("docs/x.md", b"x"), file("src/a.rs", b"new"), file("src/b.rs", b"same")];
    let hash = code_hash(&folder[2..], &CoverRules::default());
    let mut recorded = receipt("aaaaaaaaaaaaaaaa", "00").receipt;
    recorded.code.commit = Some("saved".into());
    recorded.code.clean = Some(true);
    let entries_read = Cell::new(0);
    let digested = RefCell::new(Vec::<String>::new());
    let digest = |entry: &CoverEntry| {
        digested.borrow_mut().push(entry.path.clone());
        receipts::entry_digest(entry)
    };
    let disputed_tests = |_: &receipts::Dispute| Vec::new();
    let anywhere = |_: &Check| -> Vec<StoredReceipt> { Vec::new() };
    let files_read = Cell::new(0);
    let named = |id: &str| CheckReport {
        id: "unit".into(),
        receipt: Some(id.into()),
        platform: Some("macos-aarch64".into()),
        receipt_verdict: Some(Verdict::Receipt(receipts::Verdict::Failed)),
        verdict: Verdict::Unproven,
        ..CheckReport::default()
    };
    type Recorded = Result<Receipt, ReceiptFileError>;
    type Row<'a> = (&'a str, Cover, StoredReceipt, Recorded, usize, &'a [&'a str], usize, CheckReport);
    let rows: [Row; 5] = [
        (
            "a: stale, the covered subset digested and the changed path named against the receipt's file",
            check.cover.clone(),
            receipt("aaaaaaaaaaaaaaaa", "00"),
            Ok(recorded.clone()),
            1,
            &["src/a.rs", "src/b.rs"],
            1,
            CheckReport { changed: vec!["src/a.rs".into(), "src/gone.rs".into()], ..named("aaaaaaaaaaaaaaaa") },
        ),
        (
            "b: on the same hash, nothing read or digested",
            check.cover.clone(),
            receipt("bbbbbbbbbbbbbbbb", &hash),
            Ok(recorded.clone()),
            0,
            &[],
            0,
            CheckReport {
                reason: Some(
                    "receipt bbbbbbbbbbbbbbbb is failed, which does not answer: ccjin run runs the check again".into(),
                ),
                ..named("bbbbbbbbbbbbbbbb")
            },
        ),
        (
            "c: stale, its receipt's file cannot be read: the read's error, not its path",
            check.cover.clone(),
            receipt("cccccccccccccccc", "00"),
            Err(ReceiptFileError::Io { path: "x".into(), error: "denied".into() }),
            1,
            &["src/a.rs", "src/b.rs"],
            1,
            CheckReport {
                reason: Some("receipt cccccccccccccccc cannot be read: denied".into()),
                ..named("cccccccccccccccc")
            },
        ),
        (
            "d: stale, its receipt's file is not a receipt: that error's text",
            check.cover.clone(),
            receipt("dddddddddddddddd", "00"),
            Err(ReceiptFileError::NameMismatch { path: "x".into(), name: "n".into(), text_id: "t".into() }),
            1,
            &["src/a.rs", "src/b.rs"],
            1,
            CheckReport {
                reason: Some("x: the name n does not match the text, whose id is t".into()),
                ..named("dddddddddddddddd")
            },
        ),
        (
            "e: package with no record of the changed paths",
            Cover::Package(Some("unit".into())),
            receipt("aaaaaaaaaaaaaaaa", "00"),
            Ok(recorded),
            1,
            &["src/a.rs", "src/b.rs"],
            1,
            CheckReport { changed_not_known: true, reason: None, changed: vec![], ..named("aaaaaaaaaaaaaaaa") },
        ),
    ];
    for (name, cover, receipt, files_recorded, reads_expected, digested_expected, files_expected, expected) in rows {
        entries_read.set(0);
        digested.borrow_mut().clear();
        files_read.set(0);
        let check = Check { cover, ..check.clone() };
        let reads = StatusReads {
            disputed_tests: &disputed_tests,
            entries: &|| {
                entries_read.set(entries_read.get() + 1);
                Ok(&folder[..])
            },
            receipt: &|_| {
                files_read.set(files_read.get() + 1);
                files_recorded.clone()
            },
            changed: &|r, under, digests, _| {
                assert_eq!(r.id, "aaaaaaaaaaaaaaaa", "{name}");
                assert_eq!(r.code.commit.as_deref(), Some("saved"), "{name}");
                assert_eq!(r.code.clean, Some(true), "{name}");
                assert_eq!(r.code.before, "00", "{name}");
                assert_eq!(digests.keys().collect::<Vec<_>>(), ["src/a.rs", "src/b.rs"], "{name}");
                if matches!(check.cover, Cover::Package(_)) {
                    assert_eq!(under.unwrap(), ["manifest", "src"], "{name}");
                    return ChangedFiles::NotKnown;
                }
                assert_eq!(under.unwrap(), ["src"], "{name}");
                ChangedFiles::Named(vec![
                    FileChange { path: "src/a.rs".into(), change: ChangeKind::Modified },
                    FileChange { path: "src/gone.rs".into(), change: ChangeKind::Removed },
                ])
            },
            digest: &digest,
            anywhere: &anywhere,
        };
        let base = CheckReport { id: "unit".into(), ..CheckReport::default() };
        let report = check_changed(base, &receipt, &check, &hash, &["src".into(), "manifest".into()], &reads);
        assert_eq!(report, expected, "{name}");
        assert_eq!(entries_read.get(), reads_expected, "{name}: times the entries were read");
        assert_eq!(*digested.borrow(), digested_expected, "{name}: paths digested");
        assert_eq!(files_read.get(), files_expected, "{name}: times its file was read");
    }
}
