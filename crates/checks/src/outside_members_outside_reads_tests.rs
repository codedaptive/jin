use crate::outside_members::outside_members_tests::{app, assert_rows, check, outside_reads, package, plain, with, Row, Want};

#[test]
fn outside_members_lists_what_only_outside_members_depend_on() {
    let to_b = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n";
    let to_a = "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n";
    let rows: Vec<Row> = vec![
        (
            "an outside member's path dependency outside the members",
            outside_reads(&[], &["ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "a dependency the package shares with an outside member",
            outside_reads(&["vendor/shared"], &["vendor/shared"], &[("vendor/shared", &plain("shared"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "a chain from an outside member",
            outside_reads(&[], &["ext/a"], &[("ext/a", to_b), ("ext/b", &plain("b"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/a/Cargo.toml", "ext/b/Cargo.toml"]),
        ),
        (
            "an outside member's dependency outside the repository is passed over",
            outside_reads(&[], &["../far", "ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "an outside member's dependency with no Cargo.toml",
            with(outside_reads(&[], &["ghost"], &[]), "ghost/src/lib.rs", ""),
            "",
            check("cargo", package(), app),
            Want::Error(
                "the path dependency `d0` of crates/beta/Cargo.toml has no ghost/Cargo.toml git sees: name the paths in \
                 covers, or add them with also",
                "",
                false,
            ),
        ),
        (
            "the top reached as a dependency of an outside member",
            outside_reads(&[], &["."], &[]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "a cycle from an outside member ends",
            outside_reads(&[], &["ext/a"], &[("ext/a", to_b), ("ext/b", to_a)]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/a/Cargo.toml", "ext/b/Cargo.toml"]),
        ),
    ];
    assert_rows(rows);
}
