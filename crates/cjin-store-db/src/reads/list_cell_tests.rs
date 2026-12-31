// codechi:test zut
use super::list_cell;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};

#[test]
fn list_cell_reads_a_list_or_names_the_problem() {
    for (cell, expected) in [
        (Some(Text(r#"["a","b"]"#.into())), Ok(vec!["a".to_owned(), "b".to_owned()])),
        (None, Err("it has no tests")),
        (Some(Blob(vec![1])), Err("its tests cannot be read")),
        (Some(Text("[".into())), Err("its tests cannot be parsed")),
    ] {
        let mut row = StorageRow { values: Default::default() };
        if let Some(value) = cell { row.values.insert("entries".into(), value); }
        let actual = list_cell::<Vec<String>>(&row, "entries", "tests", |text| serde_json::from_str(text));
        assert_eq!(actual, expected.map_err(str::to_owned));
    }
}
