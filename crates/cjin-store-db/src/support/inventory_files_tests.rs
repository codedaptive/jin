use super::associations;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;

#[test]
fn association_damage_never_supplies_a_partial_list_or_an_empty_key() {
    let row = |key, files| StorageRow::new(values(&[("key", key), ("files", files)], &[]));
    for broken in [r#"[["id","tests/"],["id"]]"#, r#"[[null,"tests/"]]"#, "null", "["] {
        let rows = vec![
            row("bad", broken),
            row("", r#"[["b","src/"],["a","src/main.rs"]]"#),
            StorageRow::new(values(&[("source", "cargo:root"), ("files", "[]")], &[])),
        ];
        let mut unread = vec![];
        let files = associations(rows, "cargo:root", &mut unread);
        assert_eq!(files["bad"], Err("its test files cannot be decoded".into()), "{broken}");
        assert_eq!(files[""], Ok(vec![("b".into(), "src/".into()), ("a".into(), "src/main.rs".into())]));
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].unread.name, "the cargo listing of root");
        assert_eq!(unread[0].key.last(), Some(&None));
    }
}
