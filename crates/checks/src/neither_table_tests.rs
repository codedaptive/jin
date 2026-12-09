use crate::neither_table::neither_table;
use crate::{Check, Cover, Kind};

#[test]
fn neither_table_names_the_check_and_the_manifest() {
    let rows = [
        (
            "tests",
            "crates/odd/Cargo.toml",
            "check `tests`: crates/odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the \
             manifest, or name the package with -p or `package`",
        ),
        (
            "unit",
            "Cargo.toml",
            "check `unit`: Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the manifest, or \
             name the package with -p or `package`",
        ),
    ];
    let mut failures = Vec::new();
    for (id, manifest, want) in rows {
        let check = Check::new(id.into(), "jin.toml".into(), vec!["cargo".into()], Kind::Test, Cover::Package(None));
        let got = neither_table(&check, manifest);
        if got.to_string() != want || got.is_read_failure() || got.is_no_package() {
            failures.push(format!("{id}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
