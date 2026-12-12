use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::directory::test_receipt;
use crate::receipt::{ReceiptFileError, ReceiptHead, RunScope, StoredReceipt, Verdict};

use super::{update_directory, DirectoryPart, FileStamp, IndexedFile};

type Contents = BTreeMap<PathBuf, Result<ReceiptHead, ReceiptFileError>>;
type Listing = Vec<(PathBuf, Option<FileStamp>)>;

const BUILT_AT: Option<i128> = Some(1000);

fn path(name: &str) -> PathBuf {
    PathBuf::from(format!("validation/jin/unit/{name}.json"))
}

fn stamp(size: u64, mtime_ns: i128, ctime_ns: i128, ino: u64) -> FileStamp {
    FileStamp { size, mtime_ns, ctime_ns, dev: 7, ino }
}

fn head(started_ms: u64, replaces: &[&str]) -> ReceiptHead {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", started_ms, Verdict::Proven, &["t"]);
    ReceiptHead {
        without_files: sealed.receipt,
        folder: PathBuf::from("validation/jin/unit"),
        replaces: replaces.iter().map(|id| (*id).to_owned()).collect(),
    }
}

fn not_json(name: &str) -> Result<ReceiptHead, ReceiptFileError> {
    Err(ReceiptFileError::NotJson { path: path(name) })
}

/// Runs `update_directory` with a reader over `now`, returning the part, the flag and the files read, in order.
fn run(previous: Option<DirectoryPart>, built_at: Option<i128>, listing: Listing, now: &Contents) -> (DirectoryPart, bool, Vec<PathBuf>) {
    let mut reads = Vec::new();
    let mut read = |file: &Path| {
        reads.push(file.to_path_buf());
        now[file].clone()
    };
    let (part, changed) = update_directory(previous, built_at, listing, &mut read);
    (part, changed, reads)
}

fn base_listing() -> Listing {
    vec![
        (path("a"), Some(stamp(10, 500, 500, 1))),
        (path("b"), Some(stamp(20, 500, 500, 2))),
        (path("c"), Some(stamp(30, 500, 500, 3))),
    ]
}

fn base_contents() -> Contents {
    BTreeMap::from([(path("a"), Ok(head(1, &[]))), (path("b"), Ok(head(2, &["old1"]))), (path("c"), not_json("c"))])
}

fn with(mut listing: Listing, name: &str, new: Option<FileStamp>) -> Listing {
    listing.iter_mut().filter(|(file, _)| *file == path(name)).for_each(|(_, kept)| *kept = new);
    listing
}

#[test]
fn update_directory_fresh_build_holds_each_file_its_receipt_and_replaces() {
    let (a, b) = (head(1, &[]), head(2, &["old1"]));
    let (part, changed, reads) = run(None, BUILT_AT, base_listing(), &base_contents());
    assert!(changed);
    assert_eq!(reads, vec![path("a"), path("b"), path("c")]);
    let expected = DirectoryPart {
        files: vec![
            IndexedFile { path: path("a"), stamp: Some(stamp(10, 500, 500, 1)), outcome: Ok(a.without_files.id.clone()) },
            IndexedFile { path: path("b"), stamp: Some(stamp(20, 500, 500, 2)), outcome: Ok(b.without_files.id.clone()) },
            IndexedFile {
                path: path("c"),
                stamp: Some(stamp(30, 500, 500, 3)),
                outcome: Err(ReceiptFileError::NotJson { path: path("c") }),
            },
        ],
        receipts: vec![
            StoredReceipt { receipt: a.without_files.clone(), scope: RunScope::Whole, in_directory: true },
            StoredReceipt { receipt: b.without_files.clone(), scope: RunScope::Whole, in_directory: true },
        ],
        replaces: BTreeMap::from([(b.without_files.id.clone(), vec!["old1".to_owned()])]),
    };
    assert_eq!(part, expected);
}

#[test]
fn update_directory_reads_only_what_may_have_changed() {
    struct Row {
        name: &'static str,
        previous: Listing,
        built_at: Option<i128>,
        listing: Listing,
        now: Contents,
        reads: &'static [&'static str],
        changed: bool,
    }
    let edited_a = {
        let mut now = base_contents();
        now.insert(path("a"), Ok(head(9, &[])));
        now
    };
    let fixed_c = {
        let mut now = base_contents();
        now.insert(path("c"), Ok(head(3, &[])));
        now
    };
    let racy_a = with(base_listing(), "a", Some(stamp(10, 1000, 500, 1)));
    let racy_c = with(base_listing(), "c", Some(stamp(30, 500, 1200, 3)));
    let rows = vec![
        Row { name: "unchanged", previous: base_listing(), built_at: BUILT_AT, listing: base_listing(), now: base_contents(), reads: &[], changed: false },
        Row { name: "size edited", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "a", Some(stamp(11, 500, 500, 1))), now: edited_a.clone(), reads: &["a"], changed: true },
        Row { name: "mtime edited", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "b", Some(stamp(20, 600, 500, 2))), now: base_contents(), reads: &["b"], changed: true },
        Row { name: "ctime edited", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "a", Some(stamp(10, 500, 600, 1))), now: edited_a, reads: &["a"], changed: true },
        Row { name: "ino edited", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "b", Some(stamp(20, 500, 500, 9))), now: base_contents(), reads: &["b"], changed: true },
        Row { name: "racy mtime", previous: racy_a.clone(), built_at: BUILT_AT, listing: racy_a, now: base_contents(), reads: &["a"], changed: true },
        Row { name: "racy ctime", previous: racy_c.clone(), built_at: BUILT_AT, listing: racy_c, now: base_contents(), reads: &["c"], changed: true },
        Row { name: "no build time", previous: base_listing(), built_at: None, listing: base_listing(), now: base_contents(), reads: &["a", "b", "c"], changed: true },
        Row { name: "gone", previous: base_listing(), built_at: BUILT_AT, listing: vec![base_listing()[0].clone(), base_listing()[2].clone()], now: base_contents(), reads: &[], changed: true },
        Row { name: "refused stamp changed", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "c", Some(stamp(31, 500, 500, 3))), now: fixed_c.clone(), reads: &["c"], changed: true },
        Row { name: "no stamp", previous: base_listing(), built_at: BUILT_AT, listing: with(base_listing(), "b", None), now: base_contents(), reads: &["b"], changed: true },
        Row { name: "no stamp kept", previous: with(base_listing(), "b", None), built_at: BUILT_AT, listing: with(base_listing(), "b", None), now: base_contents(), reads: &["b"], changed: true },
    ];
    for row in rows {
        let (previous, _, _) = run(None, BUILT_AT, row.previous, &base_contents());
        let (fresh, _, _) = run(None, row.built_at, row.listing.clone(), &row.now);
        let (part, changed, reads) = run(Some(previous.clone()), row.built_at, row.listing, &row.now);
        let expected_reads: Vec<PathBuf> = row.reads.iter().map(|name| path(name)).collect();
        assert_eq!(reads, expected_reads, "{}: files read", row.name);
        assert_eq!(changed, row.changed, "{}: changed", row.name);
        assert_eq!(part, fresh, "{}: equals a fresh build", row.name);
        if !row.changed {
            assert_eq!(part, previous, "{}: equals the previous part", row.name);
        }
    }
}

#[test]
fn update_directory_keeps_a_refused_file_named_until_its_stamp_changes() {
    let (previous, _, _) = run(None, BUILT_AT, base_listing(), &base_contents());
    let (kept, _, reads) = run(Some(previous.clone()), BUILT_AT, base_listing(), &base_contents());
    assert!(reads.is_empty());
    assert_eq!(kept.files[2].outcome, Err(ReceiptFileError::NotJson { path: path("c") }));
    let fixed = head(3, &[]);
    let mut now = base_contents();
    now.insert(path("c"), Ok(fixed.clone()));
    let listing = with(base_listing(), "c", Some(stamp(31, 500, 500, 3)));
    let (read_again, _, reads) = run(Some(previous), BUILT_AT, listing, &now);
    assert_eq!(reads, vec![path("c")]);
    assert_eq!(read_again.files[2].outcome, Ok(fixed.without_files.id.clone()));
    assert_eq!(read_again.receipts.len(), 3);
}

#[test]
fn update_directory_after_a_sequence_of_changes_equals_a_fresh_build() {
    let d = (path("d"), Some(stamp(40, 500, 500, 4)));
    let mut steps: Vec<(Listing, Contents)> = Vec::new();
    let mut now = base_contents();
    now.insert(path("d"), Ok(head(4, &["old2"])));
    let mut added = base_listing();
    added.push(d.clone());
    steps.push((added.clone(), now.clone()));
    now.insert(path("a"), Ok(head(5, &["old3"])));
    steps.push((with(added.clone(), "a", Some(stamp(12, 700, 700, 1))), now.clone()));
    now.insert(path("c"), Ok(head(6, &[])));
    let fixed = with(with(added.clone(), "a", Some(stamp(12, 700, 700, 1))), "c", Some(stamp(33, 800, 800, 3)));
    steps.push((fixed.clone(), now.clone()));
    let without_b: Listing = fixed.into_iter().filter(|(file, _)| *file != path("b")).collect();
    steps.push((without_b.clone(), now.clone()));
    now.insert(path("d"), not_json("d"));
    steps.push((with(without_b, "d", Some(stamp(41, 900, 900, 4))), now.clone()));

    let (mut previous, _, _) = run(None, BUILT_AT, base_listing(), &base_contents());
    for (step, (listing, now)) in steps.into_iter().enumerate() {
        let (fresh, _, _) = run(None, BUILT_AT, listing.clone(), &now);
        let (part, changed, _) = run(Some(previous), BUILT_AT, listing, &now);
        assert!(changed, "step {step}: changed");
        assert_eq!(part, fresh, "step {step}: equals a fresh build");
        previous = part;
    }
}
