use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::Path;

use checks::{Check, Cover, Kind};
use receipts::{
    code_hash, file_digests, CodePart, CoverEntry, CoverRules, EntryContent, Outcome, Receipt, ReceiptFileError,
    RunScope, StoredReceipt,
};

use super::check_changed::check_changed;
use super::StatusReads;
use crate::report::{CheckReport, Verdict};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

/// A stored failed receipt `id`, its covered-code hash `before`, holding no covered files of its own: the files it was
/// made on come only through the reads.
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
    // The folder now: `src/a.rs` changed since the receipt, `src/b.rs` did not; `README.md` and `docs/x.md` are
    // outside the cover.
    let folder =
        [file("README.md", b"readme"), file("docs/x.md", b"x"), file("src/a.rs", b"new"), file("src/b.rs", b"same")];
    let hash = code_hash(&folder[2..], &CoverRules::default());
    let then = [file("src/a.rs", b"old"), file("src/b.rs", b"same")];
    let entries_read = Cell::new(0);
    let digested = RefCell::new(Vec::<String>::new());
    let entries = || {
        entries_read.set(entries_read.get() + 1);
        Ok(&folder[..])
    };
    let digest = |entry: &CoverEntry| {
        digested.borrow_mut().push(entry.path.clone());
        receipts::entry_digest(entry)
    };
    let disputed_tests = |_: &receipts::Dispute| Vec::new();
    let anywhere = |_: &Check| -> Vec<StoredReceipt> { Vec::new() };
    // The covered files the row's receipt file records, or why it cannot be read; each call counted.
    let recorded = RefCell::new(Ok::<BTreeMap<String, String>, ReceiptFileError>(BTreeMap::new()));
    let files_read = Cell::new(0);
    let files = |_: &StoredReceipt| {
        files_read.set(files_read.get() + 1);
        recorded.borrow().clone()
    };
    let reads = StatusReads {
        top: Path::new("/nonexistent"),
        disputed_tests: &disputed_tests,
        entries: &entries,
        files: &files,
        digest: &digest,
        anywhere: &anywhere,
    };
    let named = |id: &str| CheckReport {
        id: "unit".into(),
        receipt: Some(id.into()),
        platform: Some("macos-aarch64".into()),
        receipt_verdict: Some(Verdict::Receipt(receipts::Verdict::Failed)),
        verdict: Verdict::Unproven,
        ..CheckReport::default()
    };
    let then_files = file_digests(&then, &CoverRules::default());
    type Recorded = Result<BTreeMap<String, String>, ReceiptFileError>;
    // name, the receipt, what its file records, times the entries are read, the paths digested, times its file is
    // read, the answer.
    type Row<'a> = (&'a str, StoredReceipt, Recorded, usize, &'a [&'a str], usize, CheckReport);
    let rows: [Row; 4] = [
        (
            "a: stale, the covered subset digested and the changed path named against the receipt's file",
            receipt("aaaaaaaaaaaaaaaa", "00"),
            Ok(then_files.clone()),
            1,
            &["src/a.rs", "src/b.rs"],
            1,
            CheckReport { changed: vec!["src/a.rs".into()], ..named("aaaaaaaaaaaaaaaa") },
        ),
        (
            "b: on the same hash, nothing read or digested",
            receipt("bbbbbbbbbbbbbbbb", &hash),
            Ok(then_files),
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
    ];
    for (name, receipt, files_recorded, reads_expected, digested_expected, files_expected, expected) in rows {
        entries_read.set(0);
        digested.borrow_mut().clear();
        files_read.set(0);
        *recorded.borrow_mut() = files_recorded;
        let base = CheckReport { id: "unit".into(), ..CheckReport::default() };
        assert_eq!(check_changed(base, &receipt, &check, &hash, &reads), expected, "{name}");
        assert_eq!(entries_read.get(), reads_expected, "{name}: times the entries were read");
        assert_eq!(*digested.borrow(), digested_expected, "{name}: paths digested");
        assert_eq!(files_read.get(), files_expected, "{name}: times its file was read");
    }
}
