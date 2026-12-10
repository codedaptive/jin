use super::reach_words::reach_words;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// The own package a check at the repository top whose root package is `adder` is given.
const ADDER: Option<&str> = Some("adder");

/// (run, files, the root's own package name (None away from the top), whether the package has a library, run expected).
type Row<'a> = (&'a str, &'a str, Option<&'a str>, bool, Option<&'a str>);

#[test]
fn reach_words_runs_lib_bins_examples_and_each_reached_test_target() {
    let rows: [Row<'_>; 56] = [
        ("cargo test", "tests/run_check/reach.rs tests/x.rs src/a/b_tests.rs", ADDER, true, None),
        (
            "cargo test -- --test-threads=1",
            "",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples -- --test-threads=1"),
        ),
        (
            "cargo test -p adder -- --test-threads=1",
            "tests/x.rs",
            ADDER,
            true,
            Some("cargo test -p adder --lib --bins --examples --test x -- --test-threads=1"),
        ),
        (
            "cargo test",
            "tests/x/main.rs tests/y.rs",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples --test x --test y"),
        ),
        ("cargo test", "tests/common/mod.rs", ADDER, true, None),
        ("cargo test", "tests/x/a.rs", ADDER, true, None),
        ("cargo test", "tests/x/b/c.rs", ADDER, true, None),
        (
            "cargo test",
            "crates/runners/tests/run_check/main.rs",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples --test run_check"),
        ),
        (
            "cargo test",
            "src/lib.rs crates/k/src/a/mod.rs src/bin.rs",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples"),
        ),
        ("cargo nextest run", "tests/x.rs", ADDER, true, Some("cargo nextest run --lib --bins --examples --test x")),
        ("cargo test", "src/main.rs", ADDER, true, Some("cargo test --lib --bins --examples")),
        (
            "cargo test",
            "tests/x.rs crates/k/src/bin/tool.rs",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples --test x"),
        ),
        ("cargo test", "README.md", ADDER, true, None),
        ("cargo test", "tests/data/input.txt", ADDER, true, None),
        ("cargo test", "build.rs", ADDER, true, None),
        ("make test", "tests/x.rs", ADDER, true, None),
        ("env make cargo test", "tests/x.rs", ADDER, true, None),
        (
            "rustup run stable cargo test",
            "tests/x.rs",
            ADDER,
            true,
            Some("rustup run stable cargo test --lib --bins --examples --test x"),
        ),
        (
            "env RUST_BACKTRACE=1 cargo test",
            "",
            ADDER,
            true,
            Some("env RUST_BACKTRACE=1 cargo test --lib --bins --examples"),
        ),
        ("cargo test --lib", "tests/x.rs", ADDER, true, None),
        ("cargo test --test=x", "tests/x.rs", ADDER, true, None),
        ("cargo test --all-targets", "", ADDER, true, None),
        ("cargo test --bins", "", ADDER, true, None),
        ("cargo test --bin tool", "", ADDER, true, None),
        ("cargo test --tests", "", ADDER, true, None),
        ("cargo test --examples", "", ADDER, true, None),
        ("cargo test --example=e", "", ADDER, true, None),
        ("cargo test --benches", "", ADDER, true, None),
        ("cargo test --bench b", "", ADDER, true, None),
        ("cargo test --doc", "", ADDER, true, None),
        ("cargo test --workspace", "tests/x.rs", ADDER, true, None),
        ("cargo test --all", "", ADDER, true, None),
        ("cargo test --exclude adder", "", ADDER, true, None),
        ("cargo test --exclude=adder", "", ADDER, true, None),
        ("cargo test --manifest-path adder/Cargo.toml", "tests/x.rs", ADDER, true, None),
        ("cargo test --manifest-path=adder/Cargo.toml", "", ADDER, true, None),
        (
            "cargo test -- --manifest-path x",
            "",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples -- --manifest-path x"),
        ),
        ("cargo test -- --all", "", ADDER, true, Some("cargo test --lib --bins --examples -- --all")),
        (
            "cargo test -- --tests",
            "tests/x.rs",
            ADDER,
            true,
            Some("cargo test --lib --bins --examples --test x -- --tests"),
        ),
        (
            "cargo test -p adder",
            "tests/x.rs",
            ADDER,
            true,
            Some("cargo test -p adder --lib --bins --examples --test x"),
        ),
        ("cargo test -padder", "tests/x.rs", ADDER, true, Some("cargo test -padder --lib --bins --examples --test x")),
        (
            "cargo test --package=adder",
            "tests/x.rs",
            ADDER,
            true,
            Some("cargo test --package=adder --lib --bins --examples --test x"),
        ),
        (
            "cargo test --package adder",
            "tests/x.rs",
            ADDER,
            true,
            Some("cargo test --package adder --lib --bins --examples --test x"),
        ),
        ("cargo test -p other", "tests/x.rs", ADDER, true, None),
        ("cargo test -pother", "tests/x.rs", ADDER, true, None),
        ("cargo test --package=other", "", ADDER, true, None),
        ("cargo test -p adder -p other", "tests/x.rs", ADDER, true, None),
        ("cargo test -p", "", ADDER, true, None),
        ("cargo test -p=adder", "", ADDER, true, None),
        ("cargo test -p adder", "tests/x.rs", None, true, None),
        ("cargo test --package=adder", "tests/x.rs", None, true, None),
        ("cargo test -padder", "tests/x.rs", None, true, None),
        ("cargo test", "tests/x.rs", None, true, Some("cargo test --lib --bins --examples --test x")),
        (
            "cargo test -- -p adder",
            "tests/x.rs",
            None,
            true,
            Some("cargo test --lib --bins --examples --test x -- -p adder"),
        ),
        ("cargo test", "tests/x.rs", ADDER, false, Some("cargo test --bins --examples --test x")),
        ("cargo test -- --nocapture", "", ADDER, false, Some("cargo test --bins --examples -- --nocapture")),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(run, files, own_package, lib, expected)| {
            let got = reach_words(&words(run), &words(files), own_package, lib);
            (got != expected.map(words))
                .then(|| format!("{run} + [{files}] own_package={own_package:?} lib={lib} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
