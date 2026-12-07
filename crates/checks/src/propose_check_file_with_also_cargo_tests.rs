use crate::propose_check_file_with_also::propose_check_file_with_also_tests::{assert_rows, Row, Want};
use crate::test_file::file;
use crate::Shape;

#[test]
fn propose_check_file_with_also_proposes_cargo_checks_that_read_back_and_resolve() {
    let rows: Vec<Row> = vec![
        (
            "virtual workspace",
            vec![
                file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\", \"tools/gen\"]\nexclude = [\"crates/old\"]\n"),
                file("README.md", b"# repo\n"),
                file("crates/alpha/Cargo.toml", b"[package]\nname = \"alpha\"\n"),
                file("crates/alpha/src/lib.rs", b""),
                file("crates/alpha/tests/a.rs", b""),
                file("crates/beta/Cargo.toml", b"[package]\nname = \"beta\"\n"),
                file("crates/beta/src/lib.rs", b""),
                file("crates/beta/src/main.rs", b""),
                file("crates/beta/tests/suite/main.rs", b""),
                file("crates/empty/Cargo.toml", b"[package]\nname = \"empty\"\n"),
                file("crates/empty/README.md", b""),
                file("crates/my tool/Cargo.toml", b"[package]\nname = \"tool\"\n"),
                file("crates/my tool/src/lib.rs", b""),
                file("crates/old/Cargo.toml", b"[package\n"),
                file("tools/gen/Cargo.toml", b"[package]\nname = \"gen\"\n"),
                file("tools/gen/src/main.rs", b""),
                file("fixtures/broken/Cargo.toml", b"[package\n"),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace],
                vec![
                    ("alpha-unit", Some("crates/alpha"), &["cargo", "test", "--manifest-path", "crates/alpha/Cargo.toml", "--lib"]),
                    (
                        "alpha-integration",
                        Some("crates/alpha"),
                        &["cargo", "test", "--manifest-path", "crates/alpha/Cargo.toml", "--test", "*"],
                    ),
                    (
                        "beta-unit",
                        Some("crates/beta"),
                        &["cargo", "test", "--manifest-path", "crates/beta/Cargo.toml", "--lib", "--bins"],
                    ),
                    (
                        "beta-integration",
                        Some("crates/beta"),
                        &["cargo", "test", "--manifest-path", "crates/beta/Cargo.toml", "--test", "*"],
                    ),
                    ("gen-unit", Some("tools/gen"), &["cargo", "test", "--manifest-path", "tools/gen/Cargo.toml", "--bins"]),
                    (
                        "tool-unit",
                        Some("crates/my tool"),
                        &["cargo", "test", "--manifest-path", "crates/my tool/Cargo.toml", "--lib"],
                    ),
                ],
            ),
        ),
        (
            "one package at the top",
            vec![
                file("Cargo.toml", b"[package]\nname = \"solo\"\n"),
                file("src/lib.rs", b""),
                file("tests/it.rs", b""),
            ],
            vec![],
            Want::File(
                vec![Shape::CargoWorkspace],
                vec![
                    ("solo-unit", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--lib"]),
                    ("solo-integration", Some("."), &["cargo", "test", "--manifest-path", "Cargo.toml", "--test", "*"]),
                ],
            ),
        ),
    ];
    assert_rows(rows);
}
