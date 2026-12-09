use crate::{CheckFile, CheckIndex, Cover};

const ROOT: &str = r#"[[check]]
id = "a"
run = "cargo test"
covers = ["é/x", "src"]
[[check]]
id = "b"
run = "cargo test"
covers = [ "lib" ]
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
id = "glob"
run = "cargo test"
covers = [ "src/*.rs", "lib" ]
[[check]]
id = "list"
run = "cargo test"
covers = ["src", "tests/", "Cargo.toml"]
"#;

const NESTED: &str = r#"[[check]]
id = "nested"
run = "cargo test"
covers = [ "nested" ]
"#;

#[test]
fn cover_positions_answers_each_check_from_one_index() {
    let files = [
        CheckFile { path: "jin.toml".into(), text: ROOT.into() },
        CheckFile { path: "x/jin.toml".into(), text: NESTED.into() },
    ];
    let index = CheckIndex::new(&files);
    let checked = index.checks(&|_| false);
    assert_eq!(checked.problems, Vec::new());
    let cases = [
        // `é` is one character, so `"src"` opens at column 18, not its byte column 19.
        ("a", vec![(4, 11), (4, 18)]),
        ("b", vec![(8, 12)]),
        ("multiline", vec![(13, 3), (14, 7)]),
        ("repository", vec![]),
        ("package", vec![]),
        ("nested", vec![(4, 12)]),
        ("glob", vec![(26, 12), (26, 24)]),
        ("list", vec![(30, 11), (30, 18), (30, 28)]),
        // `a` with its two written items replaced by one path: the lengths differ.
        ("replaced", vec![]),
    ];
    for (id, positions) in cases {
        let source_id = if id == "replaced" { "a" } else { id };
        let mut check = checked.checks.iter().find(|check| check.id == source_id).unwrap().clone();
        if id == "replaced" {
            check.cover = Cover::Paths(vec!["a".into()]);
        }
        assert_eq!(index.cover_positions(&check), positions, "{id}");
    }
}
