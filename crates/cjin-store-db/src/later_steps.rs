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
    let versions = || C::int("versions").with_default(ccsrv_db::persistence_kit::TypedValue::Int(0));
    if version >= super::CALLS {
        tables.push(t("call_ids", vec![C::int("slot"), C::int("last")], &["slot"]));
        tables.push(t("calls", vec![C::int("id"), C::int("pid"), C::int("started_ms")], &["id"]));
        migrations.push(Migration { from_version: 7, to_version: 8, operations: Vec::new() });
    }
    if version >= super::RETENTION {
        tables.push(t("version_sets", vec![C::int("id"), C::text("runner"), C::text("tools")], &["id"]));
        let holds = ["holder", "name", "what", "id"];
        tables.push(t("holds", holds.map(C::text).into(), &holds));
        tables.push(t("prune_cursor", vec![C::int("slot"), C::text("cursor")], &["slot"]));
        indices.push(index("version_sets_tools", "version_sets", &["runner", "tools"]));
        indices.push(index("holds_name", "holds", &["holder", "name"]));
        indices.push(index("holds_item", "holds", &["what", "id"]));
        migrations.push(Migration {
            from_version: 8, to_version: 9,
            operations: vec![SchemaOperation::AddColumn { table: "observations".into(), column: versions() }],
        });
    }
    if version >= super::CALLER_ENV {
        tables.push(t("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], &["receipt", "name"]));
        migrations.push(Migration { from_version: 9, to_version: 10, operations: Vec::new() });
    }
    if version >= super::ENV_DIGEST {
        tables.push(t("env_digest_pending", vec![C::int("slot")], &["slot"]));
        migrations.push(Migration {
            from_version: 10, to_version: 11,
            operations: vec![SchemaOperation::Custom {
                sqlite: Some("INSERT INTO \"env_digest_pending\" (\"slot\") VALUES (0);".into()), postgresql: None }],
        });
    }
    if mode == ccsrv_db::OpenMode::Write && version >= super::BUILD_TIME {
        migrations.push(Migration {
            from_version: super::ENV_DIGEST, to_version: super::BUILD_TIME,
            operations: vec![SchemaOperation::AddColumn { table: "crate_builds".into(), column: C::text("time").nullable() }],
        });
    }
    if version >= super::BUILD_WRITES {
        tables.push(t("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]));
        migrations.push(Migration { from_version: super::BUILD_TIME, to_version: super::BUILD_WRITES, operations: Vec::new() });
    }
}
