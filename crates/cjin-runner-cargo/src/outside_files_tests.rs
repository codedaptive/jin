// codechi:test zut
use super::outside_files;
use cjin_rows::{Row, OUT};
use std::path::Path;

#[test]
fn selects_sorted_outside_package_files() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    let names = Row::new(OUT, empty.to_string_lossy().into_owned(), "hash");
    assert!(outside_files(&[names], dir.path()).is_empty());

    let cases = [
        ("/d/pkg/src/z.rs", true),
        ("/d/pkg2/not-in-package.rs", false),
        ("/d/pkg/tests/top.rs", false),
        ("/d/pkg/target/top.rs", false),
        ("/d/pkg/.git/config", false),
        ("/d/pkg/benches/top.rs", false),
        ("/d/pkg/examples/top.rs", false),
        ("/d/pkg/src/tests/nested.rs", true),
        ("/d/pkg/src/target/nested.rs", true),
        ("/d/pkg/src/.git/nested.rs", true),
        ("/d/pkg/src/benches/nested.rs", true),
        ("/d/pkg/src/examples/nested.rs", true),
        ("/d/pkg/src", false),
        ("/d/pkg", false),
        ("/d/other.rs", false),
        ("/d/pkg/Cargo.toml", true),
    ];
    let rows: Vec<_> = cases.iter().map(|(name, _)| Row::new(OUT, *name, "hash")).collect();
    let actual = outside_files(&rows, Path::new("/d/pkg"));
    for (name, included) in cases {
        assert_eq!(actual.contains(&Row::new(OUT, name, "hash")), included, "{name}");
    }
    assert_eq!(actual, vec![
        Row::new(OUT, "/d/pkg/Cargo.toml", "hash"),
        Row::new(OUT, "/d/pkg/src/.git/nested.rs", "hash"),
        Row::new(OUT, "/d/pkg/src/benches/nested.rs", "hash"),
        Row::new(OUT, "/d/pkg/src/examples/nested.rs", "hash"),
        Row::new(OUT, "/d/pkg/src/target/nested.rs", "hash"),
        Row::new(OUT, "/d/pkg/src/tests/nested.rs", "hash"),
        Row::new(OUT, "/d/pkg/src/z.rs", "hash"),
    ]);
}
