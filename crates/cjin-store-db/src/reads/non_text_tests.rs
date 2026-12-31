use super::non_text;
use ccsrv_db::persistence_kit::{Column, StoragePredicate::{Gte, IsNull, Lt, Or}, TypedValue::{Blob, Text}};

#[test]
fn selects_null_numbers_and_blobs_on_the_requested_column() {
    for (table, field) in [("receipt_states", "id"), ("receipts", "node")] {
        let predicate = non_text(table, field);
        let Or(terms) = predicate else { panic!("{predicate:?}") };
        let [IsNull(null), Lt(number, Text(text)), Gte(blob, Blob(bytes))] = terms.as_slice() else {
            panic!("{terms:?}");
        };
        let column = Column::new(table, field);
        assert_eq!([null, number, blob], [&column; 3]);
        assert!(text.is_empty() && bytes.is_empty(), "{terms:?}");
    }
}
