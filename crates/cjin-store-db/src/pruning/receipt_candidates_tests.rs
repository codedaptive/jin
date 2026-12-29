use super::rank;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Text}};

#[test]
fn only_readable_receipts_rank_by_the_state_sequence() {
    for (in_state, column, cell, expected) in [
        (true, "sequence", Int(8), Ok(("c".to_owned(), 8))),
        (true, "sequence", Blob(vec![255]), Err("its sequence cannot be read")),
        (false, "sequence", Blob(vec![255]), Err("its sequence cannot be read")),
        (false, "code", Blob(vec![255]), Err("its code cannot be read")),
        (false, "children", Text("[".into()), Err("its children cannot be parsed")),
        (true, "node", Blob(vec![255]), Err("its node cannot be read")),
        (true, "level", Blob(vec![255]), Err("its level cannot be read")),
    ] {
        let mut row = StorageRow { values: values(&[
            ("node", "z"), ("level", "zut"), ("code", "c"), ("tests", "[]"), ("children", "[]"),
        ], &[("sequence", 1)]) };
        let mut state = StorageRow { values: values(&[
            ("node", "z"), ("level", "zut"), ("files", "{}"), ("outside", "{}"),
        ], &[("sequence", 2), ("complete", 1)]) };
        let target = if in_state { &mut state } else { &mut row };
        target.values.insert(column.into(), cell);
        assert_eq!(rank(&row, Some(&state)), expected.map_err(String::from), "{in_state} {column}");
    }
}
