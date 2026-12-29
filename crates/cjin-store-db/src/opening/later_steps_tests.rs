// codechi:test zut
use super::later_steps;

#[test]
fn declarations_for_each_known_version() {
    let mut failed = Vec::new();
    for (version, expected) in [
        (1,  [false, false, false, false, true,  true,  true,  true,  true]),
        (2,  [false, false, false, false, true,  true,  true,  true,  true]),
        (3,  [false, false, false, false, true,  true,  true,  true,  true]),
        (4,  [false, false, false, false, true,  true,  true,  true,  true]),
        (5,  [false, false, false, false, true,  true,  true,  true,  true]),
        (6,  [false, false, false, false, true,  true,  true,  true,  true]),
        (7,  [false, false, false, false, true,  true,  true,  true,  true]),
        (8,  [false, false, false, false, true,  true,  true,  true,  true]),
        (9,  [false, false, false, false, true,  true,  true,  true,  true]),
        (10, [false, false, false, false, true,  true,  true,  true,  true]),
        (11, [false, false, false, false, false, false, false, false, false]),
        (13, [false, false, false, false, false, false, false, false, false]),
        (14, [false, false, false, false, true,  false, false, false, false]),
        (15, [false, false, false, false, true,  true,  true,  true,  true]),
        (16, [false, false, false, true,  true,  true,  true,  true,  true]),
        (17, [true,  false, false, true,  true,  true,  true,  true,  true]),
        (19, [true,  false, false, true,  true,  true,  true,  true,  true]),
        (20, [true,  false, false, true,  true,  true,  true,  true,  true]),
        (21, [true,  true,  true,  true,  true,  true,  true,  true,  true]),
    ] {
        let mut tables = Vec::new();
        let mut indices = Vec::new();
        later_steps(version, &mut tables, &mut indices);
        let column = |table: &str, name: &str| {
            tables.iter().find(|item| item.name == table)
                .map(|item| item.columns.iter().any(|column| column.name == name))
        };
        let actual = [
            column("version_sets", "root"),
            column("holds", "serial"),
            Some(indices.iter().any(|item| item.name == "holds_serial")),
            Some(tables.iter().any(|item| item.name == "store_identity")),
            Some(tables.iter().any(|item| item.name == "build_writes")),
            column("calls", "folder"),
            column("calls", "head"),
            column("calls", "kind"),
            column("calls", "last_write"),
        ];
        if actual != expected.map(Some) {
            failed.push(format!("version {version}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn declarations_for_a_newer_store() {
    let mut tables = Vec::new();
    let mut indices = Vec::new();
    later_steps(22, &mut tables, &mut indices);
    let column = |table: &str, name: &str| {
        tables.iter().find(|item| item.name == table)
            .map(|item| item.columns.iter().any(|column| column.name == name))
    };
    assert_eq!([
        column("version_sets", "root"),
        column("holds", "serial"),
        Some(indices.iter().any(|item| item.name == "holds_serial")),
        Some(tables.iter().any(|item| item.name == "store_identity")),
        Some(tables.iter().any(|item| item.name == "build_writes")),
        column("calls", "folder"),
        column("calls", "head"),
        column("calls", "kind"),
        column("calls", "last_write"),
    ], [Some(true); 9]);
}
