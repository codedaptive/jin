use ccsrv_db::{
    persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{History, Live, Prune, Receipt, Receipts, UnreadKind};
use cjin_store_db::{open_store, store_path};
use std::path::Path;

fn receipt(node: &str, level: &str, code: &str, state: &str) -> Receipt {
    Receipt::new(
        node.into(), level.into(), code.into(),
        [("file".into(), state.into())].into(), Default::default(), vec![], vec![],
    ).unwrap()
}

fn raw_db(dir: &Path) -> Db {
    let table = |name: &str, columns: Vec<C>| TableDeclaration::new(name, columns, vec!["id".into()]);
    let tables = vec![
        table("receipts", vec![C::text("id"), C::text("node"), C::text("level"), C::text("code"), C::text("outcome"), C::text("tests"), C::text("children"), C::int("sequence")]),
        table("receipt_states", vec![C::text("id"), C::text("node"), C::text("level"), C::text("files"), C::text("outside"), C::int("sequence"), C::int("complete")]),
    ];
    Db::open(&store_path(dir, "proof"), &SchemaDeclaration::new("ccjin", 22, tables), OpenMode::Write, &cjin_store_db::db_options().unwrap()).unwrap()
}

fn by_id(table: &str, id: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))
}

fn set<const N: usize>(raw: &Db, table: &str, id: &str, cells: [(&str, TypedValue); N]) {
    let values = cells.map(|(column, value)| (column.to_string(), value));
    let changed = raw.write(|s| s.update(table, values.into(), &by_id(table, id)).map_err(Db::kit)).unwrap();
    assert_eq!(changed, 1);
}

fn stored(raw: &Db, table: &str, id: &str, column: &str) -> Vec<Option<TypedValue>> {
    let rows = raw.read(|s| s.query(table, Some(&by_id(table, id)), &[], None, None).map_err(Db::kit)).unwrap();
    rows.iter().map(|row| row.get(column).cloned()).collect()
}

fn blob() -> TypedValue {
    TypedValue::Blob(vec![0xff])
}

fn planted_sequence(sequence: &str) -> TypedValue {
    match sequence {
        "X'FF'" => blob(),
        number => TypedValue::Int(number.parse().unwrap()),
    }
}

fn fractional_sequence_case(table: &str) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let older = receipt("zone:a", "zut", "code", "older");
    let newer = receipt("zone:a", "zut", "code", "newer");
    store.save_receipt(&older).unwrap();
    let id = store.save_receipt(&newer).unwrap();
    let columns = match table {
        "receipts" => vec![C::text("id"), C::text("node"), C::text("level"), C::text("code"), C::text("outcome"), C::text("tests"), C::text("children"), C::int("sequence")],
        "receipt_states" => vec![C::text("id"), C::text("node"), C::text("level"), C::text("files"), C::text("outside"), C::int("sequence"), C::int("complete")],
        _ => unreachable!(),
    };
    let schema = SchemaDeclaration::new("ccjin", 22, vec![TableDeclaration::new(table, columns, vec!["id".into()])]);
    let raw = Db::open(&store_path(dir.path(), "proof"), &schema, OpenMode::Write, &cjin_store_db::db_options().unwrap()).unwrap();
    let which = StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id));
    let changed = raw.write(|rows| rows.update(table, [("sequence".into(), TypedValue::Float(0.5))].into(), &which).map_err(Db::kit)).unwrap();
    assert_eq!(changed, 1);
    let rows = raw.read(|rows| rows.query(table, Some(&which), &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("sequence"), Some(&TypedValue::Float(0.5)));
    for _ in 0..2 {
        let found = match table {
            "receipts" => store.receipt_for("zone:a", "zut", "code"),
            "receipt_states" => store.latest_receipt("zone:a", "zut"),
            _ => unreachable!(),
        }.unwrap();
        assert_eq!(found, None);
    }
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, if table == "receipts" { "zone:a zut code" } else { "zone:a zut ?" });
    assert_eq!(unread[0].reason, "its sequence cannot be read");
}

#[test]
fn receipt_for_masks_exact_key_fractional_sequence() { fractional_sequence_case("receipts"); }

#[test]
fn latest_receipt_masks_exact_key_fractional_sequence() { fractional_sequence_case("receipt_states"); }

fn receipt_for_case(column: &str, damaged_node: &str, damaged_level: &str, sequence: &str, masks: bool) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let readable = receipt("zone:a", "zut", "code", "readable");
    let damaged = receipt(damaged_node, damaged_level, "other", "damaged");
    store.save_receipt(&readable).unwrap();
    let id = store.save_receipt(&damaged).unwrap();
    let raw = raw_db(dir.path());
    set(&raw, "receipts", &readable.id(), [("sequence", TypedValue::Int(2))]);
    set(&raw, "receipts", &id, [(column, blob()), ("sequence", planted_sequence(sequence))]);
    for _ in 0..2 {
        assert_eq!(store.receipt_for("zone:a", "zut", "code").unwrap(),
            if masks { None } else { Some(readable.clone()) });
    }
    let unread = store.unread_calls();
    if (column == "level" && damaged_node != "zone:a")
        || (column == "code" && (damaged_node != "zone:a" || damaged_level != "zut"))
    {
        return;
    }
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    let name = match column {
        "node" => format!("? {damaged_level} other"),
        "level" => format!("{damaged_node} ? other"),
        "code" => format!("{damaged_node} {damaged_level} ?"),
        _ => unreachable!(),
    };
    assert_eq!(unread[0].name, name);
    assert!(unread[0].reason.contains(column), "{unread:?}");
}

macro_rules! receipt_for_cases {
    ($($name:ident: $column:literal, $node:literal, $level:literal, $seq:literal, $masks:literal;)+) => {
        $(#[test] fn $name() { receipt_for_case($column, $node, $level, $seq, $masks); })+
    };
}

receipt_for_cases! {
    receipt_for_node_newer: "node", "zone:b", "zit", "3", true;
    receipt_for_level_newer: "level", "zone:a", "zit", "3", true;
    receipt_for_code_newer: "code", "zone:a", "zut", "3", true;
    receipt_for_level_other_node: "level", "zone:b", "zit", "3", false;
    receipt_for_code_other_node: "code", "zone:b", "zut", "3", false;
    receipt_for_code_other_level: "code", "zone:a", "zit", "3", false;
    receipt_for_node_equal: "node", "zone:b", "zit", "2", true;
    receipt_for_node_older: "node", "zone:b", "zit", "1", false;
    receipt_for_node_unreadable_sequence: "node", "zone:b", "zit", "X'FF'", true;
    receipt_for_level_equal: "level", "zone:a", "zit", "2", true;
    receipt_for_level_older: "level", "zone:a", "zit", "1", false;
    receipt_for_level_unreadable_sequence: "level", "zone:a", "zit", "X'FF'", true;
    receipt_for_code_equal: "code", "zone:a", "zut", "2", true;
    receipt_for_code_older: "code", "zone:a", "zut", "1", false;
    receipt_for_code_unreadable_sequence: "code", "zone:a", "zut", "X'FF'", true;
}

fn latest_receipt_case(column: &str, damaged_node: &str, damaged_level: &str, sequence: &str, masks: bool) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let readable = receipt("zone:a", "zut", "code", "readable");
    let damaged = receipt(damaged_node, damaged_level, "other", "damaged");
    store.save_receipt(&readable).unwrap();
    let id = store.save_receipt(&damaged).unwrap();
    let raw = raw_db(dir.path());
    set(&raw, "receipt_states", &readable.id(), [("sequence", TypedValue::Int(2))]);
    set(&raw, "receipt_states", &id, [(column, blob()), ("sequence", planted_sequence(sequence))]);
    for _ in 0..2 {
        assert_eq!(store.latest_receipt("zone:a", "zut").unwrap(),
            if masks { None } else { Some(readable.clone()) });
    }
    let unread = store.unread_calls();
    if column == "level" && damaged_node != "zone:a" {
        return;
    }
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    let name = if column == "node" { format!("? {damaged_level} ?") } else { format!("{damaged_node} ? ?") };
    assert_eq!(unread[0].name, name);
    assert!(unread[0].reason.contains(column), "{unread:?}");
}

macro_rules! latest_receipt_cases {
    ($($name:ident: $column:literal, $node:literal, $level:literal, $seq:literal, $masks:literal;)+) => {
        $(#[test] fn $name() { latest_receipt_case($column, $node, $level, $seq, $masks); })+
    };
}

latest_receipt_cases! {
    latest_receipt_node_newer: "node", "zone:b", "zit", "3", true;
    latest_receipt_level_newer: "level", "zone:a", "zit", "3", true;
    latest_receipt_level_other_node: "level", "zone:b", "zit", "3", false;
    latest_receipt_node_equal: "node", "zone:b", "zit", "2", true;
    latest_receipt_node_older: "node", "zone:b", "zit", "1", false;
    latest_receipt_node_unreadable_sequence: "node", "zone:b", "zit", "X'FF'", true;
    latest_receipt_level_equal: "level", "zone:a", "zit", "2", true;
    latest_receipt_level_older: "level", "zone:a", "zit", "1", false;
    latest_receipt_level_unreadable_sequence: "level", "zone:a", "zit", "X'FF'", true;
}

fn save_receipt_case(sequence: &str) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let old = receipt("zone:a", "zut", "code", "old");
    let damaged = receipt("zone:a", "zut", "code", "damaged");
    let new = receipt("zone:a", "zut", "code", "new");
    store.save_receipt(&old).unwrap();
    let damaged_id = store.save_receipt(&damaged).unwrap();
    let raw = raw_db(dir.path());
    set(&raw, "receipts", &damaged_id, [("code", blob()), ("sequence", planted_sequence(sequence))]);
    let new_id = store.save_receipt(&new).unwrap();
    assert_eq!(stored(&raw, "receipts", &new_id, "sequence"), [Some(TypedValue::Int(2))]);
    assert_eq!(stored(&raw, "receipts", &damaged_id, "code"), [Some(TypedValue::Blob(vec![0xff]))]);
    assert_eq!(stored(&raw, "receipts", &damaged_id, "sequence"),
        [Some(if sequence == "2" { TypedValue::Int(2) } else { TypedValue::Blob(vec![0xff]) })]);
    assert_eq!(store.receipt_for("zone:a", "zut", "code").unwrap(), None);
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut ?");
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert!(stored(&raw, "receipts", &damaged_id, "id").is_empty());
    assert_eq!(store.receipt_for("zone:a", "zut", "code").unwrap(), Some(new));
}

fn save_state_case(sequence: &str) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let old = receipt("zone:a", "zut", "code", "old");
    let damaged = receipt("zone:a", "zut", "code", "damaged");
    let new = receipt("zone:a", "zut", "code", "new");
    store.save_receipt(&old).unwrap();
    let damaged_id = store.save_receipt(&damaged).unwrap();
    let raw = raw_db(dir.path());
    set(&raw, "receipt_states", &damaged_id, [("level", blob()), ("sequence", planted_sequence(sequence))]);
    let new_id = store.save_receipt(&new).unwrap();
    assert_eq!(stored(&raw, "receipt_states", &new_id, "sequence"),
        [Some(TypedValue::Int(if sequence == "2" { 3 } else { 2 }))]);
    assert_eq!(stored(&raw, "receipt_states", &damaged_id, "level"), [Some(TypedValue::Blob(vec![0xff]))]);
    assert_eq!(stored(&raw, "receipt_states", &damaged_id, "sequence"),
        [Some(if sequence == "2" { TypedValue::Int(2) } else { TypedValue::Blob(vec![0xff]) })]);
    assert_eq!(store.latest_receipt("zone:a", "zut").unwrap(),
        if sequence == "2" { Some(new.clone()) } else { None });
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a ? ?");
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert!(stored(&raw, "receipt_states", &damaged_id, "id").is_empty());
    assert_eq!(store.latest_receipt("zone:a", "zut").unwrap(), Some(new));
}

#[test]
fn save_state_newer_readable_sequence_wins_despite_key_damage() { save_state_case("2"); }

#[test]
fn save_state_unordered_key_damage_remains_masking_until_prune() { save_state_case("X'FF'"); }

#[test]
fn save_receipt_tied_key_damage_remains_masking_until_prune() { save_receipt_case("2"); }

#[test]
fn save_receipt_unordered_key_damage_remains_masking_until_prune() { save_receipt_case("X'FF'"); }
