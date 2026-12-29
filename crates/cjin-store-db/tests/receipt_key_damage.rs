use ccsrv_db::OpenMode;
use cjin_store::{History, Live, Prune, Receipt, Receipts, UnreadKind};
use cjin_store_db::{open_store, store_path};
use std::path::Path;

fn receipt(node: &str, level: &str, code: &str, state: &str) -> Receipt {
    Receipt::new(
        node.into(), level.into(), code.into(),
        [("file".into(), state.into())].into(), Default::default(), vec![], vec![],
    ).unwrap()
}

fn sql(dir: &Path, statement: &str) -> String {
    let output = std::process::Command::new("sqlite3")
        .arg(store_path(dir, "proof")).arg(statement).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap().trim().into()
}

fn receipt_for_case(column: &str, damaged_node: &str, damaged_level: &str, sequence: &str, masks: bool) {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let readable = receipt("zone:a", "zut", "code", "readable");
    let damaged = receipt(damaged_node, damaged_level, "other", "damaged");
    store.save_receipt(&readable).unwrap();
    let id = store.save_receipt(&damaged).unwrap();
    sql(dir.path(), &format!("UPDATE receipts SET sequence=2 WHERE id='{}'; \
        UPDATE receipts SET {column}=X'FF', sequence={sequence} WHERE id='{id}';", readable.id()));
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
    sql(dir.path(), &format!("UPDATE receipt_states SET sequence=2 WHERE id='{}'; \
        UPDATE receipt_states SET {column}=X'FF', sequence={sequence} WHERE id='{id}';", readable.id()));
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
    sql(dir.path(), &format!("UPDATE receipts SET code=X'FF', sequence={sequence} WHERE id='{damaged_id}';"));
    let new_id = store.save_receipt(&new).unwrap();
    assert_eq!(sql(dir.path(), &format!("SELECT sequence FROM receipts WHERE id='{new_id}';")), "2");
    assert_eq!(sql(dir.path(), &format!("SELECT typeof(code), hex(code), typeof(sequence), hex(sequence) FROM receipts WHERE id='{damaged_id}';")),
        if sequence == "2" { "blob|FF|integer|32" } else { "blob|FF|blob|FF" });
    assert_eq!(store.receipt_for("zone:a", "zut", "code").unwrap(), None);
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a zut ?");
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert_eq!(sql(dir.path(), &format!("SELECT count(*) FROM receipts WHERE id='{damaged_id}';")), "0");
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
    sql(dir.path(), &format!("UPDATE receipt_states SET level=X'FF', sequence={sequence} WHERE id='{damaged_id}';"));
    let new_id = store.save_receipt(&new).unwrap();
    assert_eq!(sql(dir.path(), &format!("SELECT sequence FROM receipt_states WHERE id='{new_id}';")),
        if sequence == "2" { "3" } else { "2" });
    assert_eq!(sql(dir.path(), &format!("SELECT typeof(level), hex(level), typeof(sequence), hex(sequence) FROM receipt_states WHERE id='{damaged_id}';")),
        if sequence == "2" { "blob|FF|integer|32" } else { "blob|FF|blob|FF" });
    assert_eq!(store.latest_receipt("zone:a", "zut").unwrap(),
        if sequence == "2" { Some(new.clone()) } else { None });
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].kind, UnreadKind::Receipt);
    assert_eq!(unread[0].name, "zone:a ? ?");
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert_eq!(sql(dir.path(), &format!("SELECT count(*) FROM receipt_states WHERE id='{damaged_id}';")), "0");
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
