use ccsrv_db::persistence_kit::{ColumnDeclaration as C, IndexDeclaration, Migration, SchemaOperation, SchemaDeclaration, TableDeclaration};

pub(super) fn schema(mode: ccsrv_db::OpenMode, version: i32) -> SchemaDeclaration {
    let t = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|k| k.to_string()).collect())
    };
    let row_cols = || vec![C::text("kind"), C::text("name"), C::text("hash")];
    let versions = || C::int("versions").with_default(ccsrv_db::persistence_kit::TypedValue::Int(0));
    let mut observations = vec![
        C::text("id"), C::text("test"), C::text("key"), C::text("outcome"), C::int("forgotten"), C::int("time"), C::text("caller"),
    ];
    if version >= super::RETENTION {
        observations.push(versions());
    }
    let mut tables = vec![
        t("inventory", vec![C::text("source"), C::text("key"), C::text("tests"), C::int("time")], &["source", "key"]),
        t("inventory_rows", [vec![C::text("source"), C::text("key")], row_cols()].concat(), &["source", "key", "kind", "name"]),
        t(
            "registrations",
            vec![C::text("test"), C::text("key"), C::int("duration_ms"), C::text("platform"), C::int("time")],
            &["test", "key"],
        ),
        t("registration_rows", [vec![C::text("test"), C::text("key")], row_cols()].concat(), &["test", "key", "kind", "name"]),
        t("paths", [row_cols(), vec![C::text("test"), C::text("key")]].concat(), &["kind", "name", "hash", "test", "key"]),
        t("observations", observations, &["id"]),
        t("outputs", vec![C::text("id"), C::text("text")], &["id"]),
        t(
            "invocations",
            vec![
                C::text("id"), C::text("caller"), C::text("kind"), C::text("reason"),
                C::int("picked"), C::int("answered"), C::int("ran"), C::int("refused"), C::int("seconds"),
            ],
            &["id"],
        ),
        t(
            "findings",
            vec![C::text("id"), C::text("kind"), C::text("test"), C::text("files"), C::text("message"), C::int("time")],
            &["id"],
        ),
        t("row_hashes", row_cols(), &["kind", "name", "hash"]),
        t(
            "groups",
            vec![C::text("name"), C::text("hash"), C::text("kind"), C::text("member"), C::text("member_hash")],
            &["name", "hash", "kind", "member"],
        ),
    ];
    if version >= 2 {
        tables.push(t("input_blocks", vec![C::int("id"), C::text("data")], &["id"]));
        tables.push(t("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]));
        tables.push(t("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")],
            &["scope", "owner", "key"]));
    }
    if mode == ccsrv_db::OpenMode::Write {
        tables.push(t("test_programs", vec![C::text("test"), C::text("program")], &["test", "program"]));
        tables.push(t("crate_builds", vec![C::text("unit"), C::text("artifact"), C::text("reads")], &["unit", "artifact"]));
        tables.push(t("last_faults", vec![C::text("test"), C::text("message")], &["test"]));
    }
    let index =
        |name: &str, table: &str, cols: &[&str]| IndexDeclaration::new(name, table, cols.iter().map(|c| c.to_string()).collect());
    let mut indices = vec![
        index("registration_rows_test", "registration_rows", &["test"]),
        index("paths_name", "paths", &["kind", "name"]),
        index("observations_test", "observations", &["test", "key"]),
        index("groups_member", "groups", &["kind", "member", "member_hash"]),
    ];
    if version < 3 {
        return SchemaDeclaration::new("ccjin", version, tables).with_indices(indices);
    }
    tables.push(t("receipts", vec![
        C::text("id"), C::text("node"), C::text("level"), C::text("code"), C::text("outcome"),
        C::text("tests"), C::text("children"), C::int("sequence"),
    ], &["id"]));
    indices.push(index("receipts_lookup", "receipts", &["node", "level", "code", "sequence"]));
    if version >= 4 {
        let mut states = vec![C::text("id"), C::text("node"), C::text("level"), C::text("files"), C::text("outside"), C::int("sequence")];
        if version >= 5 {
            states.push(C::int("complete").with_default(ccsrv_db::persistence_kit::TypedValue::Int(0)));
        }
        tables.push(t("receipt_states", states, &["id"]));
        indices.push(index("receipt_states_latest", "receipt_states", &["node", "level", "sequence"]));
    }
    let mut migrations = vec![Migration {
        from_version: 2, to_version: 3,
        operations: ["claims", "recordings", "imports"].into_iter()
            .map(|name| SchemaOperation::DropTable { name: name.into() }).collect(),
    }];
    if version >= 4 {
        migrations.push(Migration { from_version: 3, to_version: 4, operations: Vec::new() });
    }
    if version >= 5 {
        tables.push(t("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], &["position"]));
        tables.push(t("input_members", vec![C::text("digest"), C::int("position")], &["digest", "position"]));
        tables.push(t("receipt_tests", vec![C::text("test"), C::text("receipt")], &["test", "receipt"]));
        tables.push(t("receipt_children", vec![C::text("child"), C::text("receipt")], &["child", "receipt"]));
        indices.push(index("input_rows_row", "input_rows", &["kind", "name", "hash"]));
        indices.push(index("input_rows_name", "input_rows", &["name"]));
        indices.push(index("input_members_position", "input_members", &["position"]));
        indices.push(index("input_links_digest", "input_links", &["digest"]));
        indices.push(index("receipt_tests_receipt", "receipt_tests", &["receipt"]));
        indices.push(index("receipt_children_receipt", "receipt_children", &["receipt"]));
        migrations.push(Migration {
            from_version: 4,
            to_version: 5,
            operations: vec![SchemaOperation::AddColumn { table: "receipt_states".into(), column: C::int("complete").with_default(ccsrv_db::persistence_kit::TypedValue::Int(0)) }],
        });
    }
    if version >= 6 {
        indices.push(index("receipt_states_sequence", "receipt_states", &["sequence"]));
        migrations.push(Migration { from_version: 5, to_version: 6, operations: Vec::new() });
    }
    if version >= 7 {
        indices.push(index("invocations_id", "invocations", &["id"]));
        let drop = ["receipts", "receipt_states", "receipt_tests", "receipt_children"].map(|table| format!("DELETE FROM \"{table}\";"));
        migrations.push(Migration {
            from_version: 6, to_version: 7,
            operations: vec![SchemaOperation::Custom { sqlite: Some(drop.join("\n")), postgresql: None }],
        });
    }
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
    SchemaDeclaration::new("ccjin", version, tables).with_indices(indices).with_migrations(migrations)
}
