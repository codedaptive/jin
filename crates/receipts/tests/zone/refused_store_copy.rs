use std::fs;

use receipts::{check_folder_name, open_store, ReceiptFileError, RefusedCopy, RunScope, Verdict};
use serde_json::json;
use tempfile::TempDir;

use crate::store::publish_fixture;

#[test]
fn corrupted_store_copy_is_refused_when_the_index_is_built() {
    for (scope, shared) in [(RunScope::Failed, false), (RunScope::Whole, true)] {
        let repo = TempDir::new().unwrap();
        let (sealed, scope, names) = crate::support::receipt(scope, "platform", 1, Verdict::Proven);
        let mut store = open_store(repo.path()).unwrap();
        let (sealed, published) = publish_fixture(&mut store, &sealed, &names, scope, b"", &json!({})).unwrap();
        assert_eq!(published.shared, shared);
        let check = &sealed.receipt.check.id;
        let id = &sealed.receipt.id;
        let folder = check_folder_name(check);
        drop(store);

        let path = repo.path().join(".jin/receipts").join(&folder).join(format!("{id}.json"));
        fs::write(&path, "{ torn").unwrap();
        fs::remove_file(repo.path().join(".jin/index.json")).unwrap();
        let store = open_store(repo.path()).unwrap();
        assert_eq!(store.refused_copies(), vec![RefusedCopy {
            check_folder: folder,
            id: id.clone(),
            error: ReceiptFileError::NotJson { path },
        }]);
        let found = store.receipts(check);
        assert_eq!(found.iter().filter(|stored| stored.receipt.id == *id).count(), usize::from(shared));
        assert!(found.iter().all(|stored| stored.in_directory));
    }
}
