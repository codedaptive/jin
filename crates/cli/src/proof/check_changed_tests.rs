use std::cell::{Cell, RefCell};
use std::path::Path;

use checks::{Check, Cover, Kind};
use receipts::{code_hash, file_digests, CodePart, CoverEntry, CoverRules, EntryContent, Outcome, Receipt, StoredReceipt};

use super::check_changed::check_changed;
use super::StatusReads;
use crate::report::{CheckReport, Verdict};

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

/// A failed receipt `id` made on `code`, its covered-code hash `before`.
fn receipt(id: &str, before: &str, code: &[CoverEntry]) -> Receipt {
    Receipt {
        id: id.into(),
        platform: "macos-aarch64".into(),
        code: CodePart { before: before.into(), files: file_digests(code, &CoverRules::default()), ..Default::default() },
        outcome: Outcome { verdict: receipts::Verdict::Failed, reason: String::new(), exit_code: Some(1) },
        ..Default::default()
    }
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
    let reads = StatusReads {
        top: Path::new("/nonexistent"),
        disputed_tests: &disputed_tests,
        entries: &entries,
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
    // name, the receipt, times the entries are read, the paths digested, the answer.
    let rows: [(&str, Receipt, usize, &[&str], CheckReport); 2] = [
        (
            "a: stale, the covered subset digested and the changed path named",
            receipt("aaaaaaaaaaaaaaaa", "00", &then),
            1,
            &["src/a.rs", "src/b.rs"],
            CheckReport { changed: vec!["src/a.rs".into()], ..named("aaaaaaaaaaaaaaaa") },
        ),
        (
            "b: on the same hash, nothing read or digested",
            receipt("bbbbbbbbbbbbbbbb", &hash, &folder[2..]),
            0,
            &[],
            CheckReport {
                reason: Some(
                    "receipt bbbbbbbbbbbbbbbb is failed, which does not answer: ccjin run runs the check again".into(),
                ),
                ..named("bbbbbbbbbbbbbbbb")
            },
        ),
    ];
    for (name, receipt, reads_expected, digested_expected, expected) in rows {
        entries_read.set(0);
        digested.borrow_mut().clear();
        let base = CheckReport { id: "unit".into(), ..CheckReport::default() };
        assert_eq!(check_changed(base, &receipt, &check, &hash, &reads), expected, "{name}");
        assert_eq!(entries_read.get(), reads_expected, "{name}: times the entries were read");
        assert_eq!(*digested.borrow(), digested_expected, "{name}: paths digested");
    }
}
