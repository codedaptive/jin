use std::collections::BTreeMap;
use std::path::PathBuf;

use super::{ReceiptsMode, Store, StoreIndex};

#[test]
fn replaces_named_gives_the_ids_the_index_keeps_for_the_receipt() {
    let index = StoreIndex {
        replaces: BTreeMap::from([(
            "1111111111111111".to_owned(),
            vec!["2222222222222222".to_owned(), "3333333333333333".to_owned()],
        )]),
        ..StoreIndex::default()
    };
    let store =
        Store { root: PathBuf::from("/repo"), base: PathBuf::from("/repo/.jin"), index, mode: ReceiptsMode::Shared };
    let rows: [(&str, &str, Vec<String>); 2] = [
        ("names two", "1111111111111111", vec!["2222222222222222".to_owned(), "3333333333333333".to_owned()]),
        ("names none", "2222222222222222", vec![]),
    ];
    for (case, id, expected) in rows {
        assert_eq!(store.replaces_named(id), expected, "{case}");
    }
}
