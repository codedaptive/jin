use ccsrv_db::persistence_kit::{ColumnDeclaration as C, TableDeclaration};

const WITH_INPUT_BLOCKS: [i32; 9] = [2, 3, 4, 5, 6, 7, 8, 9, 10];
const WITH_INPUT_ROWS: [i32; 6] = [5, 6, 7, 8, 9, 10];
const WITH_CALLER_ENV: [i32; 1] = [10];

pub(super) fn value_tables(version: i32) -> Vec<(TableDeclaration, &'static str)> {
    let t = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|k| k.to_string()).collect())
    };
    let text = |names: &[&str]| names.iter().map(|name| C::text(*name)).collect::<Vec<_>>();
    let mut tables = vec![
        (t("inventory_rows", text(&["source", "key", "kind", "name", "hash"]), &["source", "key", "kind", "name"]), "hash"),
        (t("registration_rows", text(&["test", "key", "kind", "name", "hash"]), &["test", "key", "kind", "name"]), "hash"),
        (t("paths", text(&["kind", "name", "hash", "test", "key"]), &["kind", "name", "hash", "test", "key"]), "hash"),
        (t("row_hashes", text(&["kind", "name", "hash"]), &["kind", "name", "hash"]), "hash"),
        (t("groups", text(&["name", "hash", "kind", "member", "member_hash"]), &["name", "hash", "kind", "member"]), "member_hash"),
        (t("crate_builds", text(&["unit", "artifact", "reads"]), &["unit", "artifact"]), "reads"),
    ];
    if WITH_INPUT_BLOCKS.contains(&version) {
        tables.push((t("input_blocks", vec![C::int("id"), C::text("data")], &["id"]), "data"));
    }
    if WITH_INPUT_ROWS.contains(&version) {
        let columns = vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")];
        tables.push((t("input_rows", columns, &["position"]), "hash"));
    }
    if WITH_CALLER_ENV.contains(&version) {
        tables.push((t("receipt_caller_env", text(&["receipt", "name", "value"]), &["receipt", "name"]), "value"));
    }
    tables
}
