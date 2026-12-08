use std::fs::{self, OpenOptions};
use std::io::Write;

use receipts::{check_dir, open_store, ReceiptFileError, RunScope, Verdict};
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn edited_directory_receipts_are_reexamined() {
    for restore_mtime in [false, true] {
        let repo = TempDir::new().unwrap();
        let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
        let folder = check_dir(repo.path(), "unit");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("{}.json", sealed.receipt.id));
        fs::write(&path, &sealed.text).unwrap();
        let store = open_store(repo.path()).unwrap();
        assert!(store.receipts("unit").iter().any(|r| r.receipt.id == sealed.receipt.id));

        let metadata = fs::metadata(&path).unwrap();
        let modified = metadata.modified().unwrap();
        let bytes = if restore_mtime { vec![b' '; sealed.text.len()] } else { b"not a receipt".to_vec() };
        let mut file = OpenOptions::new().write(true).truncate(true).open(&path).unwrap();
        file.write_all(&bytes).unwrap();
        if restore_mtime {
            file.set_modified(modified).unwrap();
            let after = fs::metadata(&path).unwrap();
            assert_eq!(after.len(), metadata.len());
            assert_eq!(after.modified().unwrap(), modified);
        } else {
            assert_ne!(fs::metadata(&path).unwrap().len(), metadata.len());
        }
        drop(file);

        let store = open_store(repo.path()).unwrap();
        assert_eq!(store.refused_files(), vec![ReceiptFileError::NotJson { path: path.clone() }], "restore_mtime={restore_mtime}");
        assert!(!store.receipts("unit").iter().any(|r| r.receipt.id == sealed.receipt.id), "restore_mtime={restore_mtime}");
    }
}
