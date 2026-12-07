//! The lean directory read (`read_directory_heads`) of 200 receipts with 10,000 code.files entries each keeps under
//! 50 MiB of extra heap on the test thread; the threshold is at directory_memory.rs:13. Source: Orc-Jin #5684
//! (creator's 1.4 GB in tessera from `ccjin status`). The fixture has no reach member, so the bound covers receipts
//! without one; a reach member carries its base receipt whole (src/receipt/reach.rs:12). The fixture is about 200 MB,
//! written in a scratch folder the test makes and removes.

use std::collections::BTreeMap;
use std::fs;

use receipts::{check_dir, seal_receipt, CheckPart, CodePart, Receipt};
use tempfile::TempDir;

const THRESHOLD: usize = 50 * 1024 * 1024;

#[test]
fn directory_read_keeps_under_fifty_mib_extra_heap() {
    let repo = TempDir::new().unwrap();
    for check_number in 0..200 {
        let check = format!("heap-check-{check_number:03}");
        let files: BTreeMap<String, String> = (0..10_000)
            .map(|n| (format!("src/m{:02}/file-{n:05}.rs", n % 100), format!("{n:064x}")))
            .collect();
        let receipt = Receipt {
            check: CheckPart { id: check.clone(), kind: "test".into(), ..Default::default() },
            code: CodePart { files, ..Default::default() },
            selection: "all".into(),
            ..Default::default()
        };
        let sealed = seal_receipt(receipt);
        let folder = check_dir(repo.path(), &check);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
    }

    let (listing, peak) = super::memory::extra_heap(|| receipts::read_directory_heads(repo.path()));
    assert_eq!(listing.heads.len(), 200);
    assert!(listing.refused.is_empty(), "refused: {:?}", listing.refused);
    assert!(listing.heads.iter().all(|head| head.without_files.code.files.is_empty()), "a head kept its files");
    println!("directory heap: {peak} bytes");
    assert!(peak < THRESHOLD, "directory heap: {peak} bytes, threshold: {THRESHOLD} bytes");
}
