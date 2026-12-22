// codechi:test zut
use crate::kinds::kinds;
use procio::ReadKind;
use std::collections::BTreeMap;

#[test]
fn maps_each_path_to_its_input_kind() {
    let rows = [
        ("probe", ReadKind::Probe, cjin_rows::STAT),
        ("list", ReadKind::List, cjin_rows::LIST),
        ("open", ReadKind::Open, cjin_rows::WT),
        ("write", ReadKind::Write, cjin_rows::WT),
        ("create", ReadKind::Create, cjin_rows::WT),
    ];
    assert_eq!(
        kinds(BTreeMap::from(rows.map(|(path, kind, _)| (path.into(), kind)))),
        BTreeMap::from(rows.map(|(path, _, expected)| (path.into(), expected))),
    );
}
