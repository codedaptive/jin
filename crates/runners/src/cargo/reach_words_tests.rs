use super::reach_package::ReachPackage;
use super::reach_words::reach_words;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

const ADDER: Option<&str> = Some("adder");

type Row<'a> = (&'a str, &'a str, Option<&'a str>, bool, Result<&'a str, &'a str>);

#[test]
fn reach_words_narrows_targets_and_filters_by_module_path() {
    let rows: &[Row<'_>] = &[
        ("cargo test", "tests/run_check/reach.rs tests/x.rs src/a/b_tests.rs", ADDER, true, Ok("cargo test --lib --bins --examples --test run_check --test x")),
        (
            "cargo test -- --test-threads=1",
            "",
            ADDER,
            true,
            Err("Ting names no test of the check"),
        ),
        (
            "cargo test -p adder -- --test-threads=1",
            "tests/x.rs",
            ADDER,
            true,
            Ok("cargo test -p adder --lib --bins --examples --test x -- --test-threads=1"),
        ),
        (
            "cargo test",
            "tests/x/main.rs tests/y.rs",
            ADDER,
            true,
            Ok("cargo test --lib --bins --examples --test x --test y"),
        ),
        ("cargo test", "tests/common/mod.rs", ADDER, true, Err("a named test file is in no target: tests/common/mod.rs")),
        ("cargo test", "tests/x/a.rs", ADDER, true, Ok("cargo test --lib --bins --examples --test x -- a::")),
        ("cargo test", "tests/x/b/c.rs", ADDER, true, Ok("cargo test --lib --bins --examples --test x -- b::c::")),
        (
            "cargo test",
            "crates/runners/tests/run_check/main.rs",
            ADDER,
            true,
            Ok("cargo test --lib --bins --examples --test run_check"),
        ),
        (
            "cargo test",
            "src/lib.rs crates/k/src/a/mod.rs src/bin.rs",
            ADDER,
            true,
            Ok("cargo test --lib --bins --examples"),
        ),
        ("cargo nextest run", "tests/x.rs", ADDER, true, Ok("cargo nextest run --lib --bins --examples --test x")),
        ("cargo test", "src/main.rs", ADDER, true, Ok("cargo test --lib --bins --examples")),
        (
            "cargo test",
            "tests/x.rs crates/k/src/bin/tool.rs",
            ADDER,
            true,
            Ok("cargo test --lib --bins --examples --test x"),
        ),
        ("cargo test", "README.md", ADDER, true, Err("a named test file is in no target: README.md")),
        ("cargo test", "tests/data/input.txt", ADDER, true, Err("a named test file is in no target: tests/data/input.txt")),
        ("cargo test", "build.rs", ADDER, true, Err("a named test file is in no target: build.rs")),
        ("make test", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("env make cargo test", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        (
            "rustup run stable cargo test",
            "tests/x.rs",
            ADDER,
            true,
            Ok("rustup run stable cargo test --lib --bins --examples --test x"),
        ),
        (
            "env RUST_BACKTRACE=1 cargo test",
            "",
            ADDER,
            true,
            Err("Ting names no test of the check"),
        ),
        ("cargo test --lib", "tests/x.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --test=x", "tests/x.rs", ADDER, true, Ok("cargo test --test=x")),
        ("cargo test --all-targets", "", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --bins", "", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --bin tool", "", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --tests", "", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --examples", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --example=e", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --benches", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --bench b", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --doc", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --workspace", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --all", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --exclude adder", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --exclude=adder", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --manifest-path adder/Cargo.toml", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --manifest-path=adder/Cargo.toml", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        (
            "cargo test -- --manifest-path x",
            "",
            ADDER,
            true,
            Err("Ting names no test of the check"),
        ),
        ("cargo test -- --all", "", ADDER, true, Err("Ting names no test of the check")),
        (
            "cargo test -- --tests",
            "tests/x.rs",
            ADDER,
            true,
            Ok("cargo test --lib --bins --examples --test x -- --tests"),
        ),
        (
            "cargo test -p adder",
            "tests/x.rs",
            ADDER,
            true,
            Ok("cargo test -p adder --lib --bins --examples --test x"),
        ),
        ("cargo test -padder", "tests/x.rs", ADDER, true, Ok("cargo test -padder --lib --bins --examples --test x")),
        (
            "cargo test --package=adder",
            "tests/x.rs",
            ADDER,
            true,
            Ok("cargo test --package=adder --lib --bins --examples --test x"),
        ),
        (
            "cargo test --package adder",
            "tests/x.rs",
            ADDER,
            true,
            Ok("cargo test --package adder --lib --bins --examples --test x"),
        ),
        ("cargo test -p other", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -pother", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --package=other", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -p adder -p other", "tests/x.rs", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -p", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -p=adder", "", ADDER, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -p adder", "tests/x.rs", None, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test --package=adder", "tests/x.rs", None, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test -padder", "tests/x.rs", None, true, Err("the runner cannot run a set of tests by name")),
        ("cargo test", "tests/x.rs", None, true, Ok("cargo test --lib --bins --examples --test x")),
        (
            "cargo test -- -p adder",
            "tests/x.rs",
            None,
            true,
            Ok("cargo test --lib --bins --examples --test x -- -p adder"),
        ),
        ("cargo test", "tests/x.rs", ADDER, false, Ok("cargo test --bins --examples --test x")),
        ("cargo test -- --nocapture", "", ADDER, false, Err("Ting names no test of the check")),
        ("cargo test", "src/cargo/failed_command_tests.rs", ADDER, true,
            Ok("cargo test --lib --bins --examples -- cargo::failed_command_tests::")),
        ("cargo test", "src/b_tests.rs src/a_tests.rs src/b_tests.rs", ADDER, true,
            Ok("cargo test --lib --bins --examples -- b_tests:: a_tests::")),
        ("cargo test", "src/a/b/mod.rs", ADDER, true, Ok("cargo test --lib --bins --examples -- a::b::")),
        ("cargo test", "src/lib.rs", ADDER, true, Ok("cargo test --lib --bins --examples")),
        ("cargo test", "tests/it/main.rs", ADDER, true, Ok("cargo test --lib --bins --examples --test it")),
        ("cargo test", "src/bin/tool.rs", ADDER, true, Ok("cargo test --lib --bins --examples")),
        ("cargo test", "src/a_tests.rs tests/it/x.rs", ADDER, true,
            Ok("cargo test --lib --bins --examples --test it -- a_tests:: x::")),
        ("cargo test", "tests/it/x.rs tests/x/y.rs tests/it/y.rs", ADDER, true,
            Ok("cargo test --lib --bins --examples --test it --test x -- x:: y::")),
        ("cargo test --lib -- --skip integration::", "src/a_tests.rs", ADDER, true,
            Ok("cargo test --lib -- --skip integration:: a_tests::")),
        ("cargo test --lib", "tests/it/x.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --lib", "src/bin/tool.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --test it", "tests/it/x.rs src/a_tests.rs", ADDER, true, Ok("cargo test --test it -- x::")),
        ("cargo test --test=it", "tests/x/a.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --bin tool", "src/a.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --bin tool", "src/bin/tool.rs", ADDER, true, Ok("cargo test --bin tool")),
        ("cargo test --bins", "src/main.rs", ADDER, false, Ok("cargo test --bins")),
        ("cargo test --tests", "src/a.rs tests/it/x.rs", ADDER, true, Ok("cargo test --tests -- a:: x::")),
        ("cargo test --all-targets", "tests/it/x.rs", ADDER, true, Ok("cargo test --all-targets -- x::")),
        ("cargo test -- --test-threads=1 --nocapture", "src/a.rs", ADDER, true,
            Ok("cargo test --lib --bins --examples -- --test-threads=1 --nocapture a::")),
        ("cargo test -- --exact foo", "src/a.rs", ADDER, true, Ok("cargo test --lib --bins --examples -- --exact foo")),
        ("cargo test -- --tests", "src/a.rs", ADDER, true, Ok("cargo test --lib --bins --examples -- --tests")),
        ("cargo test --lib integration::", "src/integration/foo_tests.rs", ADDER, true,
            Ok("cargo test --lib -- integration::foo_tests::")),
        ("cargo test --lib -- b_tests::", "src/a_tests.rs", ADDER, true, Err("Ting names no test of the check")),
        ("cargo test --lib -- integration::", "src/integration/foo_tests.rs", ADDER, true,
            Ok("cargo test --lib -- integration::foo_tests::")),
        ("cargo test a:: --lib -- --ignored b::", "src/b.rs src/c.rs src/a.rs", ADDER, true,
            Ok("cargo test --lib -- --ignored b:: a::")),
        ("cargo test --manifest-path Cargo.toml --lib", "src/a.rs", ADDER, true,
            Ok("cargo test --manifest-path Cargo.toml --lib -- a::")),
        ("cargo test --manifest-path=./Cargo.toml --lib", "src/a.rs", ADDER, true,
            Ok("cargo test --manifest-path=./Cargo.toml --lib -- a::")),
        ("cargo test --manifest-path /pkg/Cargo.toml --lib", "src/a.rs", ADDER, true,
            Ok("cargo test --manifest-path /pkg/Cargo.toml --lib -- a::")),
        ("cargo test --manifest-path other/Cargo.toml", "src/a.rs", ADDER, true,
            Err("the runner cannot run a set of tests by name")),
        ("cargo test --lib --unknown thing", "src/a.rs", ADDER, true, Ok("cargo test --lib --unknown thing")),
    ];
    let moved_rows: &[(&str, Row<'_>)] = &[
        ("src", ("cargo test", "src/a.rs", ADDER, true, Ok("cargo test --lib --bins --examples"))),
        ("src", ("cargo test --test it", "tests/it/x.rs", ADDER, true, Ok("cargo test --test it"))),
        ("tests/it", ("cargo test --test it", "tests/it/x.rs", ADDER, true, Ok("cargo test --test it"))),
        ("crates/k/src", ("cargo test --lib", "crates/k/src/a.rs", ADDER, true, Ok("cargo test --lib"))),
    ];
    let wrong: Vec<String> = rows
        .iter()
        .map(|&row| ("", row))
        .chain(moved_rows.iter().copied())
        .filter_map(|(moved, (run, files, own_package, lib, expected))| {
            let package = ReachPackage {
                own_package,
                own_manifest: &|path| std::path::Path::new("/pkg").join(path) == std::path::Path::new("/pkg/Cargo.toml"),
                lib,
                has_main: &|dir| matches!(dir, "tests/x" | "tests/it" | "tests/run_check" | "crates/runners/tests/run_check"),
                moved: &|dir| dir == moved,
            };
            let got = reach_words(&words(run), &words(files), &package);
            (got != expected.map(words).map_err(str::to_string))
                .then(|| format!("{run} + [{files}] own_package={own_package:?} lib={lib} moved={moved} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
