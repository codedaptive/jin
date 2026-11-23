use crate::{cover_positions, read_checks, CheckFile, Cover};

const ROOT: &str = r#"[[check]]
id = "list"
run = "cargo test"
covers = ["src", "tests/", "Cargo.toml"]
[[check]]
id = "glob"
run = "cargo test"
covers = ["crates/*/src", "README.md"]
[[check]]
id = "multiline"
run = "cargo test"
covers = [
  "src",
      "tests/",
]
[[check]]
id = "repository"
run = "cargo test"
[[check]]
id = "package"
run = "cargo test"
covers = "package"
[[check]]
id = "unicode"
run = "cargo test"
covers = ["dé", "src"]
"#;

const NESTED: &str = r#"[[check]]
id = "nested"
run = "cargo test"
covers = [ "nested" ]
"#;

#[test]
fn cover_positions_gives_the_positions_of_each_check_read_checks_returned() {
    let files = [
        CheckFile { path: "tensile.toml".into(), text: ROOT.into() },
        CheckFile { path: "x/tensile.toml".into(), text: NESTED.into() },
    ];
    let checked = read_checks(&files, &|_| false);
    assert_eq!(checked.problems, Vec::new());
    let cases = [
        ("list", vec![(4, 11), (4, 18), (4, 28)]),
        ("glob", vec![(8, 11), (8, 27)]),
        ("multiline", vec![(13, 3), (14, 7)]),
        ("repository", vec![]),
        ("package", vec![]),
        ("unicode", vec![(26, 11), (26, 17)]),
        ("nested", vec![(4, 12)]),
        ("replaced", vec![]),
    ];
    for (id, positions) in cases {
        let source_id = if id == "replaced" { "list" } else { id };
        let mut check = checked.checks.iter().find(|check| check.id == source_id).unwrap().clone();
        if id == "replaced" {
            check.cover = Cover::Paths(vec!["a".into()]);
        }
        assert_eq!(cover_positions(&files, &check), positions, "{id}");
    }
}
