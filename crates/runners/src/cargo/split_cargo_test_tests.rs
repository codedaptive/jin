use super::{split_cargo_test, CargoTestParts};

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}

#[test]
fn splits_only_cargo_test_commands() {
    for (line, prefix, shared, packages, targets) in [
        ("cargo test", "cargo test", "", "", ""),
        ("cargo test -p a -pb --package=c --package d", "cargo test", "", "a b c d", ""),
        ("cargo test --lib --test x --test=y --test *", "cargo test", "", "", "--lib|--test x|--test=y|--test *"),
        ("cargo test --bin x --example e --bench b", "cargo test", "", "", "--bin x|--example e|--bench b"),
        ("cargo test --manifest-path Cargo.toml --release -- -p a", "cargo test", "--manifest-path Cargo.toml --release", "", ""),
        ("rustup run stable cargo test --lib", "rustup run stable cargo test", "", "", "--lib"),
        ("cargo +nightly test -pa", "cargo +nightly test", "", "a", ""),
    ] {
        let expected = CargoTestParts {
            prefix: words(prefix), shared: words(shared), packages: words(packages),
            targets: targets.split_terminator('|').map(words).collect(),
        };
        assert_eq!(split_cargo_test(&words(line)), Some(expected), "{line}");
    }
    for line in ["cargo nextest run", "cargo build", "make test", "cargo test -p", "cargo test --package -- x", "cargo test --test"] {
        assert_eq!(split_cargo_test(&words(line)), None, "{line}");
    }
}
