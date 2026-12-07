use crate::propose_check_file_with_also::propose_check_file_with_also_tests::{assert_rows, Row, Want, NOT_TOML_END};
use crate::test_file::file;
use crate::Shape;

#[test]
fn propose_check_file_with_also_proposes_by_shape_or_names_the_fix() {
    let rows: Vec<Row> = vec![
        (
            "pytest only",
            vec![file("pytest.ini", b"[pytest]\n"), file("tests/test_a.py", b"")],
            vec![],
            Want::File(vec![Shape::Pytest], vec![("pytest", None, &["pytest"])]),
        ),
        (
            "both",
            vec![
                file("Cargo.toml", b"[package]\nname = \"mixed\"\n"),
                file("src/lib.rs", b""),
                file("conftest.py", b""),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace, Shape::Pytest],
                vec![
                    ("mixed-unit", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--lib"]),
                    ("pytest", None, &["pytest"]),
                ],
            ),
        ),
        (
            "neither",
            vec![file("README.md", b"# repo\n"), file("src/main.go", b"")],
            vec![],
            Want::NoShape(
                "no Cargo.toml and no pytest configuration (pyproject.toml [tool.pytest.ini_options], pytest.ini, \
                 setup.cfg [tool:pytest], tox.ini [pytest] or conftest.py) at the top of the repository",
            ),
        ),
        (
            "top Cargo.toml not TOML",
            vec![file("Cargo.toml", b"[package\n")],
            vec![],
            Want::Unresolved("Cargo.toml is not valid TOML (", NOT_TOML_END),
        ),
        (
            "pyproject.toml not TOML",
            vec![file("pyproject.toml", b"[tool\n")],
            vec![],
            Want::Unresolved("pyproject.toml is not valid TOML (", NOT_TOML_END),
        ),
        (
            "top Cargo.toml refused",
            vec![file("Cargo.toml", b"[package]\nname = \"solo\"\n")],
            vec!["Cargo.toml"],
            Want::ReadFailure,
        ),
    ];
    assert_rows(rows);
}
