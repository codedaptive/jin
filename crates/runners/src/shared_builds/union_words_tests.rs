use super::union_words::union_words;
use crate::cargo::split_cargo_test;

#[test]
fn unites_packages_and_targets_once_in_first_seen_order() {
    for (left, right, expected) in [
        ("-p a", "-p b", "cargo test --no-run -p a -p b"),
        ("--manifest-path Cargo.toml --lib", "--manifest-path Cargo.toml --test *",
            "cargo test --manifest-path Cargo.toml --no-run --lib --test *"),
        ("-pz --test x", "-pz -pa --test x --lib", "cargo test --no-run -p z -p a --test x --lib"),
        ("--lib", "", "cargo test --no-run"),
        ("--no-run --lib", "--no-run --bins", "cargo test --no-run --lib --bins"),
    ] {
        let parts = [left, right].map(|args| {
            let run = format!("cargo test {args}").split_whitespace().map(String::from).collect::<Vec<_>>();
            split_cargo_test(&run).unwrap()
        });
        assert_eq!(union_words(&parts), expected.split_whitespace().collect::<Vec<_>>(), "{left}, {right}");
    }
}
