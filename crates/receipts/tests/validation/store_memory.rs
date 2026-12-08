//! Opening a store of 200 receipts with 10,000 code.files entries each uses under 50 MiB of extra heap per open;
//! threshold at store_memory.rs:16. The first open finds a hand-written index of whole receipts with no version member,
//! so it builds the index from disk without ever reading that index whole; the second open loads the lean version-3
//! index the first one saved.
//! The fixture has no reach member, so the bound covers receipts without one; a reach member carries its base receipt
//! whole (src/receipt/reach.rs:12). The roughly 200 MB fixture and whole index are written in a scratch folder the test
//! makes and removes.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};

use receipts::{check_dir, check_folder_name, open_store, seal_receipt, CheckPart, CodePart, Receipt};
use tempfile::TempDir;

const THRESHOLD: usize = 50 * 1024 * 1024;
const CHECK: &str = "heap-check";

#[test]
fn store_opens_keep_under_fifty_mib_extra_heap() {
    let repo = TempDir::new().unwrap();
    let shared = check_dir(repo.path(), CHECK);
    let local = repo.path().join(".jin/receipts").join(check_folder_name(CHECK));
    fs::create_dir_all(&shared).unwrap();
    fs::create_dir_all(&local).unwrap();
    let mut entries = Vec::new();
    for n in 0..200 {
        let files: BTreeMap<String, String> = (0..10_000)
            .map(|i| (format!("src/m{:02}/file-{i:05}.rs", i % 100), format!("{i:064x}")))
            .collect();
        let sealed = seal_receipt(Receipt {
            check: CheckPart { id: CHECK.into(), kind: "test".into(), ..Default::default() },
            code: CodePart { files, ..Default::default() },
            platform: format!("platform-{n:03}"),
            selection: "all".into(),
            ..Default::default()
        });
        let in_directory = n < 100;
        let path = if in_directory { &shared } else { &local }.join(format!("{}.json", sealed.receipt.id));
        fs::write(&path, sealed.text).unwrap();
        if !in_directory {
            fs::write(path.with_extension("scope"), "\"failed\"").unwrap();
        }
        entries.push((path, in_directory));
    }

    let index_path = repo.path().join(".jin/index.json");
    let mut index = BufWriter::new(File::create(&index_path).unwrap());
    write!(index, "{{\"receipts\":[").unwrap();
    for (n, (path, in_directory)) in entries.iter().enumerate() {
        if n != 0 {
            write!(index, ",").unwrap();
        }
        write!(index, "{{\"receipt\":").unwrap();
        io::copy(&mut File::open(path).unwrap(), &mut index).unwrap();
        let scope = if *in_directory { "whole" } else { "failed" };
        write!(index, ",\"scope\":\"{scope}\",\"in_directory\":{in_directory}}}").unwrap();
    }
    write!(index, "]}}").unwrap();
    index.flush().unwrap();
    drop(index);

    let (store, first_peak) = super::memory::extra_heap(|| open_store(repo.path()).unwrap());
    println!("store heap: first open {first_peak} bytes");
    assert!(first_peak < THRESHOLD, "store heap: first open {first_peak} bytes, threshold {THRESHOLD} bytes");
    let found = store.receipts(CHECK);
    assert_eq!(found.len(), 200);
    assert!(found.iter().all(|stored| stored.receipt.code.files.is_empty()));
    drop(found);
    drop(store);

    let (store, reopen_peak) = super::memory::extra_heap(|| open_store(repo.path()).unwrap());
    println!("store heap: first open {first_peak} bytes, reopen {reopen_peak} bytes");
    assert!(reopen_peak < THRESHOLD, "store heap: reopen {reopen_peak} bytes, threshold {THRESHOLD} bytes");
    let found = store.receipts(CHECK);
    assert_eq!(found.len(), 200);
    assert!(found.iter().all(|stored| stored.receipt.code.files.is_empty()));
    assert!(fs::metadata(index_path).unwrap().len() < 1024 * 1024);
}
