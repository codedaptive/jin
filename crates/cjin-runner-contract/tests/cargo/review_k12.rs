// codechi:test rit
use super::*;
use cjin_ting::Declaration;
use std::collections::BTreeSet;

/// Runs `name` again in a process of its own with the compiling toolchain, offline and with an empty Cargo home, as
/// `cargo_lists_and_runs_one_case` does; true in that process.
pub(super) fn isolated(name: &str) -> bool {
    if env::var_os("JIN_CARGO_FIXTURE").is_some() {
        return true;
    }
    let bin = Path::new(env!("CARGO")).parent().unwrap();
    let path = env::var_os("PATH").unwrap();
    let home = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(env::current_exe().unwrap())
        .args(["--exact", name])
        .env("JIN_CARGO_FIXTURE", "1")
        .env("PATH", env::join_paths([bin.to_path_buf()].into_iter().chain(env::split_paths(&path))).unwrap())
        .env("CARGO", env!("CARGO")).env("CARGO_NET_OFFLINE", "true")
        .env_remove("CARGO_TARGET_DIR").env("CARGO_HOME", home.path())
        .output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
    false
}

/// Writes `text` to `file` under `top`.
pub(super) fn write(top: &Path, file: &str, text: &str) {
    let path = top.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

pub(super) fn sample_files(top: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut pending = vec![top.join("sample")];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let parts: Vec<_> = path.strip_prefix(top).unwrap().iter().map(|part| part.to_string_lossy()).collect();
                out.insert(parts.join("/"));
            }
        }
    }
    out
}

/// A Ting that declares each (name, file) of `found` as a free function there.
pub(super) fn declaring(found: &[(&str, &str)]) -> ting_fake::Fake {
    let mut ting = ting_fake::Fake::default();
    for (name, file) in found {
        ting.declarations.entry(name.to_string()).or_default().push(Declaration { path: file.to_string(), qualified: name.to_string() });
    }
    ting
}

pub(super) fn file_of(runner: &Cargo, config: &RunnerConfig, id: &str) -> String {
    runner.file_of(&TestCase::parse(id, config).unwrap()).unwrap()
}

#[test]
fn a_library_and_a_binary_of_one_name_keep_their_own_test_ids() {
    if !isolated("cargo::review_k12::a_library_and_a_binary_of_one_name_keep_their_own_test_ids") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[test]\nfn in_lib() {\n    assert_eq!(one(), 1);\n}\n");
        write(top, "sample/src/main.rs", "fn main() {}\n\n#[test]\nfn in_bin() {\n    assert_eq!(sample::one(), 1);\n}\n");
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let tracked = sample_files(top);
        let ting = declaring(&[("in_lib", "sample/src/lib.rs"), ("in_bin", "sample/src/main.rs")]);
        let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx }).with_ting(&ting);
        let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
        let (lib, bin) = ("r:sample/unit/sample::in_lib", "r:sample/bin/sample::in_bin");
        assert!(found.tests.iter().any(|t| t == lib) && found.tests.iter().any(|t| t == bin), "{:?}", found.tests);
        for (id, file) in [(lib, "sample/src/lib.rs"), (bin, "sample/src/main.rs")] {
            assert_passed(&cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}")));
            assert_eq!(file_of(&cargo, config, id), file);
        }
    });
}

#[test]
fn a_test_ting_cannot_place_is_listed_with_its_target_folder() {
    if !isolated("cargo::review_k12::a_test_ting_cannot_place_is_listed_with_its_target_folder") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub mod extra;\n\npub fn one() -> i32 {\n    1\n}\n\n#[test]\nfn in_lib() {\n    assert_eq!(one(), 1);\n}\n");
        write(top, "sample/src/extra.rs", "pub fn two() -> i32 {\n    2\n}\n");
        write(top, "sample/tests/suite/main.rs", "mod more;\n");
        write(top, "sample/tests/suite/more.rs", "#[test]\nfn in_suite() {\n    assert_eq!(sample::one(), 1);\n}\n");
        write(top, "sample/tests/single.rs", "#[test]\nfn alone() {\n    assert_eq!(sample::one(), 1);\n}\n");
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let tracked = sample_files(top);
        let ting = ting_fake::Fake::default();
        let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx }).with_ting(&ting);
        let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("the listing was refused: {e:?}"));
        for (id, placed) in [
            ("r:sample/unit/sample::in_lib", "sample/src/"),
            ("r:sample/test/suite::more::in_suite", "sample/tests/suite/"),
            ("r:sample/test/single::alone", "sample/tests/single.rs"),
        ] {
            assert!(found.tests.iter().any(|t| t == id), "{id}: {:?}", found.tests);
            assert_eq!(file_of(&cargo, config, id), placed, "{id}");
        }
    });
}

#[test]
fn a_module_path_leading_to_two_files_is_never_guessed() {
    if !isolated("cargo::review_k12::a_module_path_leading_to_two_files_is_never_guessed") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/m.rs", "pub fn f() {}\n");
        write(top, "sample/src/m/mod.rs", "pub fn f() {}\n");
        let config = &ctx.config.runners[0];
        let tracked = sample_files(top);
        let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx });
        assert_eq!(file_of(&cargo, config, "r:sample/unit/sample::m::t"), "sample/src/");
    });
}

#[test]
fn a_kept_placement_answers_only_for_the_listing_it_was_made_for() {
    if !isolated("cargo::review_k12::a_kept_placement_answers_only_for_the_listing_it_was_made_for") {
        return;
    }
    let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input",
        "sample/src/lib.rs", "sample/src/first_tests.rs", "sample/src/second_tests.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        generate_lock(top);
        let test = "use super::*;\n\n#[test]\nfn checks() {\n    assert_eq!(answer(), 42);\n}\n";
        let state = |mounted: &str, first: &str, second: &str| {
            write(top, "sample/src/lib.rs", &format!("pub fn answer() -> i32 {{\n    42\n}}\n\n#[cfg(test)]\n#[path = \"{mounted}\"]\nmod tests;\n"));
            write(top, "sample/src/first_tests.rs", first);
            write(top, "sample/src/second_tests.rs", second);
            ctx.evaluator.forget();
            tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        };
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let id = "r:sample/unit/sample::tests::checks";
        let placed = |file: &str, list: bool| -> String {
            let ting = declaring(&[("checks", file)]);
            let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
            if list {
                let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
                assert!(found.tests.iter().any(|t| t == id), "{:?}", found.tests);
            }
            file_of(&cargo, config, id)
        };
        state("first_tests.rs", test, "// Spare.\n");
        assert_eq!(placed("sample/src/first_tests.rs", true), "sample/src/first_tests.rs");
        state("second_tests.rs", "// Spare.\n", test);
        assert_eq!(placed("sample/src/second_tests.rs", true), "sample/src/second_tests.rs");
        state("first_tests.rs", test, "// Spare.\n");
        assert_eq!(placed("sample/src/first_tests.rs", false), "sample/src/first_tests.rs",
            "a placement kept for another listing answered");
    });
}

#[test]
fn a_test_module_of_any_name_is_known_by_what_compiled_it() {
    if !isolated("cargo::review_k12::a_test_module_of_any_name_is_known_by_what_compiled_it") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub mod util;\n\n#[cfg(test)]\nmod checks;\n");
        write(top, "sample/src/util.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[test]\nfn one_inline() {\n    assert_eq!(one(), 1);\n}\n");
        write(top, "sample/src/checks.rs", "#[test]\nfn one_apart() {\n    assert_eq!(crate::util::one(), 1);\n}\n");
        write(top, "sample/tests/uses.rs", "#[test]\nfn one_outside() {\n    assert_eq!(sample::util::one(), 1);\n}\n");
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let tracked = sample_files(top);
        let ting = declaring(&[("one_inline", "sample/src/util.rs"), ("one_apart", "sample/src/checks.rs")]);
        let cargo = Cargo::new(Execution { tracked: &tracked, ..ctx }).with_ting(&ting);
        cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
        assert!(cargo.is_test_module("sample/src/checks.rs"));
        assert!(!cargo.is_test_module("sample/src/util.rs") && !cargo.is_test_module("sample/src/lib.rs"));
    });
}
