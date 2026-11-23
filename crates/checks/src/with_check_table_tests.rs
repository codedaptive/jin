use crate::with_check_table::with_check_table;
use crate::{read_checks, CheckFile};

const ROOT: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\nlevel = \"root\"\n";

/// `b` starts at the same line and column as `a`, in another file.
const NESTED: &str = "[[check]]\nid = \"b\"\nrun = \"cargo test\"\nlevel = \"nested\"\n";

#[test]
fn with_check_table_reads_the_table_each_check_was_read_from() {
    let files = [
        CheckFile { path: "tensile.toml".into(), text: ROOT.into() },
        CheckFile { path: "x/tensile.toml".into(), text: NESTED.into() },
    ];
    let checked = read_checks(&files, &|_| false);
    assert_eq!(checked.problems, Vec::new());
    let cases = [
        ("a", "tensile.toml", Some("root")),
        ("b", "x/tensile.toml", Some("nested")),
        ("a", "y.toml", None),
    ];
    for (id, file, level) in cases {
        let mut check = checked.checks.iter().find(|check| check.id == id).unwrap().clone();
        check.file = file.into();
        let read = with_check_table(&files, &check, |table, _| {
            table.get("level").and_then(|level| level.get_ref().as_str()).unwrap_or_default().to_string()
        });
        assert_eq!(read.as_deref(), level, "{id} in {file}");
    }
}
