// codechi:test zut
use super::{schema::schema as declared, write_schema::write_schema};
use ccsrv_db::OpenMode;

#[test]
fn write_schema_declares_the_latest_write_layout() {
    let schema = write_schema();
    let reference = declared(OpenMode::Write, 22);
    assert_eq!(schema.version, 22);
    assert_eq!(
        schema.tables.iter().map(|item| &item.name).collect::<Vec<_>>(),
        reference.tables.iter().map(|item| &item.name).collect::<Vec<_>>(),
    );
    assert_eq!(
        schema.indices.iter().map(|item| &item.name).collect::<Vec<_>>(),
        reference.indices.iter().map(|item| &item.name).collect::<Vec<_>>(),
    );
    let column = |table: &str, name: &str| {
        schema.tables.iter().find(|item| item.name == table)
            .is_some_and(|item| item.columns.iter().any(|column| column.name == name))
    };
    let missing: Vec<_> = [
        ("last_faults", "message"),
        ("inventory_files", "files"),
        ("file_times", "duration_ms"),
        ("observations", "duration_ms"),
        ("observations", "serial"),
        ("registrations", "duration_ms"),
    ]
    .into_iter()
    .filter(|(table, name)| !column(table, name))
    .collect();
    assert!(missing.is_empty(), "missing columns: {missing:?}");
    for name in ["observations_serial", "outputs_serial", "file_times_serial"] {
        assert!(schema.indices.iter().any(|item| item.name == name && item.unique), "missing unique index {name}");
    }
}
