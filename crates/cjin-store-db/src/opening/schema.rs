use ccsrv_db::persistence_kit::{ColumnDeclaration as C, IndexDeclaration, SchemaDeclaration, TableDeclaration, TypedValue};

pub(super) fn schema(mode: ccsrv_db::OpenMode, version: i32) -> SchemaDeclaration {
    let t = |name: &str, columns: Vec<C>, key: &[&str]| {
        TableDeclaration::new(name, columns, key.iter().map(|k| k.to_string()).collect())
    };
    let row_cols = || vec![C::text("kind"), C::text("name"), C::text("hash")];
    let mut observations = vec![
        C::text("id"), C::text("test"), C::text("key"), C::text("outcome"), C::int("forgotten"), C::int("time"),
        C::text("caller"), C::int("versions").with_default(TypedValue::Int(0)),
    ];
    if version >= super::schema_versions::BUILD {
        observations.push(C::text("build").nullable());
    }
    if version >= super::schema_versions::REASON {
        observations.push(C::text("reason").nullable());
    }
    let mut outputs = vec![C::text("id"), C::text("text")];
    if version >= super::schema_versions::SERIAL {
        observations.push(C::int("serial"));
        outputs.push(C::int("serial"));
    }
    let mut duration = C::int("duration_ms");
    if version >= super::schema_versions::DURATION {
        observations.push(C::int("duration_ms").nullable());
        duration = duration.nullable();
    }
    let mut tables = vec![
        t("inventory", vec![C::text("source"), C::text("key"), C::text("tests"), C::int("time")], &["source", "key"]),
        t("inventory_rows", [vec![C::text("source"), C::text("key")], row_cols()].concat(), &["source", "key", "kind", "name"]),
        t(
            "registrations",
            vec![C::text("test"), C::text("key"), duration, C::text("platform"), C::int("time")],
            &["test", "key"],
        ),
        t("registration_rows", [vec![C::text("test"), C::text("key")], row_cols()].concat(), &["test", "key", "kind", "name"]),
        t("paths", [row_cols(), vec![C::text("test"), C::text("key")]].concat(), &["kind", "name", "hash", "test", "key"]),
        t("observations", observations, &["id"]),
        t("outputs", outputs, &["id"]),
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
        t("input_blocks", vec![C::int("id"), C::text("data")], &["id"]),
        t("input_sets", vec![C::text("digest"), C::text("members")], &["digest"]),
        t("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], &["scope", "owner", "key"]),
        t("test_programs", vec![C::text("test"), C::text("program")], &["test", "program"]),
    ];
    let mut builds = vec![C::text("unit"), C::text("artifact"), C::text("reads")];
    if !matches!(version, super::schema_versions::ENV_DIGEST) {
        builds.push(C::text("time").nullable());
    }
    tables.push(t("crate_builds", builds, &["unit", "artifact"]));
    if mode == ccsrv_db::OpenMode::Write {
        tables.push(t("last_faults", vec![C::text("test"), C::text("message")], &["test"]));
    }
    tables.push(t("receipts", vec![
        C::text("id"), C::text("node"), C::text("level"), C::text("code"), C::text("outcome"),
        C::text("tests"), C::text("children"), C::int("sequence"),
    ], &["id"]));
    tables.push(t("receipt_states", vec![
        C::text("id"), C::text("node"), C::text("level"), C::text("files"), C::text("outside"), C::int("sequence"),
        C::int("complete").with_default(TypedValue::Int(0)),
    ], &["id"]));
    tables.push(t("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], &["position"]));
    tables.push(t("input_members", vec![C::text("digest"), C::int("position")], &["digest", "position"]));
    tables.push(t("receipt_tests", vec![C::text("test"), C::text("receipt")], &["test", "receipt"]));
    tables.push(t("receipt_children", vec![C::text("child"), C::text("receipt")], &["child", "receipt"]));
    let index =
        |name: &str, table: &str, cols: &[&str]| IndexDeclaration::new(name, table, cols.iter().map(|c| c.to_string()).collect());
    let mut indices = vec![
        index("registration_rows_test", "registration_rows", &["test"]),
        index("paths_name", "paths", &["kind", "name"]),
        index("observations_test", "observations", &["test", "key"]),
        index("groups_member", "groups", &["kind", "member", "member_hash"]),
        index("receipts_lookup", "receipts", &["node", "level", "code", "sequence"]),
        index("receipt_states_latest", "receipt_states", &["node", "level", "sequence"]),
        index("input_rows_row", "input_rows", &["kind", "name", "hash"]),
        index("input_rows_name", "input_rows", &["name"]),
        index("input_members_position", "input_members", &["position"]),
        index("input_links_digest", "input_links", &["digest"]),
        index("receipt_tests_receipt", "receipt_tests", &["receipt"]),
        index("receipt_children_receipt", "receipt_children", &["receipt"]),
        index("receipt_states_sequence", "receipt_states", &["sequence"]),
        index("invocations_id", "invocations", &["id"]),
    ];
    if version >= super::schema_versions::SERIAL {
        indices.push(index("observations_serial", "observations", &["serial"]).unique());
        indices.push(index("outputs_serial", "outputs", &["serial"]).unique());
    }
    super::later_steps::later_steps(version, &mut tables, &mut indices);
    SchemaDeclaration::new("ccjin", version, tables).with_indices(indices)
}
