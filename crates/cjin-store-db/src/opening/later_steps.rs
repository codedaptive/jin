use ccsrv_db::persistence_kit::{ColumnDeclaration as C, IndexDeclaration, TableDeclaration, TypedValue};

pub(super) fn later_steps(version: i32, tables: &mut Vec<TableDeclaration>, indices: &mut Vec<IndexDeclaration>) {
    let t = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|k| k.to_string()).collect())
    };
    let index =
        |name: &str, table: &str, cols: &[&str]| IndexDeclaration::new(name, table, cols.iter().map(|c| c.to_string()).collect());
    tables.push(t("call_ids", vec![C::int("slot"), C::int("last")], &["slot"]));
    let mut version_sets = vec![C::int("id"), C::text("runner"), C::text("tools")];
    if version >= super::schema_versions::ROOTS {
        version_sets.push(C::text("root").with_default(TypedValue::Text(String::new())));
    }
    tables.push(t("version_sets", version_sets, &["id"]));
    let item = ["holder", "name", "what", "id"];
    let mut holds: Vec<_> = item.map(C::text).into();
    if version >= super::schema_versions::SERIAL {
        holds.push(C::int("serial"));
        indices.push(index("holds_serial", "holds", &["serial"]).unique());
    }
    if version >= super::schema_versions::DURATION {
        tables.push(t("inventory_files", vec![C::text("source"), C::text("key"), C::text("files")], &["source", "key"]));
        tables.push(t("file_times", vec![
            C::text("id"), C::text("source"), C::text("file"), C::int("duration_ms"), C::int("serial"),
        ], &["id"]));
        indices.push(index("file_times_file", "file_times", &["source", "file"]));
        indices.push(index("file_times_serial", "file_times", &["serial"]).unique());
    }
    tables.push(t("holds", holds, &item));
    tables.push(t("prune_cursor", vec![C::int("slot"), C::text("cursor")], &["slot"]));
    indices.push(index("version_sets_tools", "version_sets", &["runner", "tools"]));
    indices.push(index("holds_name", "holds", &["holder", "name"]));
    indices.push(index("holds_item", "holds", &["what", "id"]));
    tables.push(t("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], &["receipt", "name"]));
    tables.push(t("env_digest_pending", vec![C::int("slot")], &["slot"]));
    if !matches!(version, super::schema_versions::ENV_DIGEST | super::schema_versions::BUILD_TIME) {
        tables.push(t("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]));
    }
    let mut calls = vec![C::int("id"), C::int("pid"), C::int("started_ms")];
    if !matches!(version, super::schema_versions::ENV_DIGEST | super::schema_versions::BUILD_TIME | super::schema_versions::BUILD_WRITES) {
        calls.extend(["folder", "head", "kind", "last_write"].map(|name| C::text(name).nullable()));
    }
    tables.push(t("calls", calls, &["id"]));
    if version >= super::schema_versions::FIRST_COMMIT {
        tables.push(t("store_identity", vec![C::int("slot"), C::text("first_commit")], &["slot"]));
    }
}

#[cfg(test)]
#[path = "later_steps_tests.rs"]
mod tests;
