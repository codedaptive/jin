// codechi:test zut
use super::decode_states;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Text}};
use cjin_store::States;

#[test]
fn decode_states_reads_both_maps_or_names_each_bad_cell() {
    let files = || Some(Text(r#"{"src":"one"}"#.into()));
    let outside = || Some(Text(r#"{"ext":"two"}"#.into()));
    for (files, outside, expected) in [
        (files(), outside(), Ok(States {
            files: [("src".into(), "one".into())].into(),
            outside: [("ext".into(), "two".into())].into(),
        })),
        (None, outside(), Err("it has no files")),
        (files(), None, Err("it has no outside hashes")),
        (Some(Text("[".into())), Some(Blob(vec![2])), Err("its files cannot be parsed; its outside hashes cannot be read")),
    ] {
        let mut row = StorageRow { values: Default::default() };
        if let Some(value) = files { row.values.insert("files".into(), value); }
        if let Some(value) = outside { row.values.insert("outside".into(), value); }
        assert_eq!(decode_states(&row), expected.map_err(str::to_owned));
    }
}
