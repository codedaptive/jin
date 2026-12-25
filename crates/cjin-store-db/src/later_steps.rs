use ccsrv_db::persistence_kit::{ColumnDeclaration as C, IndexDeclaration, Migration, SchemaOperation, TableDeclaration};

pub(super) fn later_steps(
    mode: ccsrv_db::OpenMode,
    version: i32,
    tables: &mut Vec<TableDeclaration>,
    indices: &mut Vec<IndexDeclaration>,
    migrations: &mut Vec<Migration>,
) {
    let t = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|k| k.to_string()).collect())
    };
    let index =
        |name: &str, table: &str, cols: &[&str]| IndexDeclaration::new(name, table, cols.iter().map(|c| c.to_string()).collect());
    tables.push(t("call_ids", vec![C::int("slot"), C::int("last")], &["slot"]));
    tables.push(t("version_sets", vec![C::int("id"), C::text("runner"), C::text("tools")], &["id"]));
    let holds = ["holder", "name", "what", "id"];
    tables.push(t("holds", holds.map(C::text).into(), &holds));
    tables.push(t("prune_cursor", vec![C::int("slot"), C::text("cursor")], &["slot"]));
    indices.push(index("version_sets_tools", "version_sets", &["runner", "tools"]));
    indices.push(index("holds_name", "holds", &["holder", "name"]));
    indices.push(index("holds_item", "holds", &["what", "id"]));
    tables.push(t("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], &["receipt", "name"]));
    tables.push(t("env_digest_pending", vec![C::int("slot")], &["slot"]));
    if mode == ccsrv_db::OpenMode::Write {
        migrations.push(Migration {
            from_version: super::ENV_DIGEST, to_version: super::BUILD_TIME,
            operations: vec![SchemaOperation::AddColumn { table: "crate_builds".into(), column: C::text("time").nullable() }],
        });
    }
    if !matches!(version, super::ENV_DIGEST | super::BUILD_TIME) {
        tables.push(t("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]));
        migrations.push(Migration { from_version: super::BUILD_TIME, to_version: super::BUILD_WRITES, operations: Vec::new() });
    }
    let mut calls = vec![C::int("id"), C::int("pid"), C::int("started_ms")];
    if !matches!(version, super::ENV_DIGEST | super::BUILD_TIME | super::BUILD_WRITES) {
        let added = ["folder", "head", "kind", "last_write"].map(|name| C::text(name).nullable());
        calls.extend(added.clone());
        migrations.push(Migration {
            from_version: super::BUILD_WRITES, to_version: super::CALL_HOLDS,
            operations: added.into_iter().map(|column| SchemaOperation::AddColumn { table: "calls".into(), column }).collect(),
        });
    }
    tables.push(t("calls", calls, &["id"]));
    if version >= super::FIRST_COMMIT {
        tables.push(t("store_identity", vec![C::int("slot"), C::text("first_commit")], &["slot"]));
        migrations.push(Migration { from_version: super::CALL_HOLDS, to_version: super::FIRST_COMMIT, operations: Vec::new() });
    }
}
