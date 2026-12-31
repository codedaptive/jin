// codechi:test zit
use super::review_k12::{isolated, write};
use super::*;

fn builds_from(name: &str, test: &str, file: &str, expected: Option<bool>) {
    if !isolated(name) {
        return;
    }
    let tracked = ["Cargo.toml", "crates/a/Cargo.toml", "crates/a/build.rs", "crates/a/src/lib.rs", "crates/a/tests/uses_helper.rs",
            "crates/a/tests/alone.rs", "crates/helper/Cargo.toml", "crates/helper/src/lib.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "Cargo.toml", "[workspace]\nmembers = ['crates/a', 'crates/helper']\nresolver = '2'\n");
        write(top, "crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\nbuild = 'build.rs'\n[dev-dependencies]\nhelper = { path = '../helper' }\n");
        write(top, "crates/a/build.rs", "fn main() {}\n");
        write(top, "crates/a/src/lib.rs", "#[test] fn in_lib() {}\n");
        write(top, "crates/a/tests/uses_helper.rs", "#[test] fn uses_helper() { assert_eq!(helper::two(), 2); }\n");
        write(top, "crates/a/tests/alone.rs", "#[test] fn alone() {}\n");
        write(top, "crates/helper/Cargo.toml", "[package]\nname = 'helper'\nversion = '0.1.0'\nedition = '2021'\n");
        write(top, "crates/helper/src/lib.rs", "pub fn two() -> i32 { 2 }\n");
        let mut listed = ctx.config.clone();
        listed.runners[0].roots = vec!["crates/a".into()];
        let ctx = Execution { config: &listed, ..ctx };
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = cargo.list(config, "crates/a").unwrap_or_else(|e| panic!("{e:?}"));
        let id = found.tests.iter().find(|id| id.ends_with(&format!("::{test}")))
            .unwrap_or_else(|| panic!("{test}: {:?}", found.tests));
        let case = TestCase::parse(id, config).unwrap();
        assert_eq!(Runner::builds_from(&cargo, &case, file), expected, "{id}: {file}");
    });
}

fn uncollected_builds_from(name: &str, source: &str, file: &str, store_reads: bool, expected: cjin_runner::UncollectedBuild) {
    if !isolated(name) {
        return;
    }
    let tracked = ["Cargo.toml", "crates/a/Cargo.toml", "crates/a/build.rs", "crates/a/src/lib.rs",
        "crates/a/tests/uses_helper.rs", "crates/a/tests/alone.rs", "crates/a/tests/odd.rs",
        "crates/helper/Cargo.toml", "crates/helper/src/lib.rs"];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "Cargo.toml", "[workspace]\nmembers = ['crates/a', 'crates/helper']\nresolver = '2'\n");
        write(top, "crates/a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\nbuild = 'build.rs'\n[dev-dependencies]\nhelper = { path = '../helper' }\n[[test]]\nname = 'odd'\npath = 'tests/odd.rs'\nharness = false\n");
        write(top, "crates/a/build.rs", "fn main() {}\n");
        write(top, "crates/a/src/lib.rs", "#[test] fn in_lib() {}\n");
        write(top, "crates/a/tests/uses_helper.rs", "#[test] fn uses_helper() { assert_eq!(helper::two(), 2); }\n");
        write(top, "crates/a/tests/alone.rs", "#[test] fn alone() {}\n");
        write(top, "crates/a/tests/odd.rs", "fn main() { if std::env::args().any(|a| a == \"--list\") { println!(\"not a line\"); return; } assert_eq!(helper::two(), 2); }\n");
        write(top, "crates/helper/Cargo.toml", "[package]\nname = 'helper'\nversion = '0.1.0'\nedition = '2021'\n");
        write(top, "crates/helper/src/lib.rs", "pub fn two() -> i32 { 2 }\n");
        let mut listed = ctx.config.clone();
        listed.runners[0].roots = vec!["crates/a".into()];
        let ctx = Execution { config: &listed, ..ctx };
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let ting = ting_fake::Fake::default();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let cargo = Cargo::new(ctx).with_ting(&ting);
        let cargo = if store_reads { cargo.with_build_reads(&store) } else { cargo };
        let found = cargo.list(config, "crates/a").unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.uncollected.iter().any(|entry| entry.path == "crates/a/tests/odd.rs"), "{:?}", found.uncollected);
        assert_eq!(Runner::uncollected_builds_from(&cargo, "crates/a", source, file), expected, "{source}: {file}");
    });
}

macro_rules! uncollected {
    ($( $name:ident: ($source:expr, $file:expr, $stored:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() {
            uncollected_builds_from(concat!("cargo::builds_from::", stringify!($name)), $source, $file, $stored, $expected);
        })+
    };
}

uncollected! {
    uncollected_linked_helper: ("crates/a/tests/odd.rs", "crates/helper/src/lib.rs", true, cjin_runner::UncollectedBuild::BuiltFrom),
    uncollected_own_source: ("crates/a/tests/odd.rs", "crates/a/tests/odd.rs", true, cjin_runner::UncollectedBuild::BuiltFrom),
    uncollected_unrelated: ("crates/a/tests/odd.rs", "crates/a/tests/alone.rs", true, cjin_runner::UncollectedBuild::NotBuiltFrom),
    uncollected_manifest: ("crates/a/tests/odd.rs", "crates/a/Cargo.toml", true, cjin_runner::UncollectedBuild::BuiltFrom),
    uncollected_folder: ("crates/a/tests", "crates/helper/src/lib.rs", true, cjin_runner::UncollectedBuild::CannotTell),
    uncollected_without_reads: ("crates/a/tests/odd.rs", "crates/helper/src/lib.rs", false, cjin_runner::UncollectedBuild::CannotTell),
}

macro_rules! rows {
    ($( $name:ident: ($test:expr, $file:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test] fn $name() {
            builds_from(concat!("cargo::builds_from::", stringify!($name)), $test, $file, $expected);
        })+
    };
}

rows! {
    linked_helper: ("uses_helper", "crates/helper/src/lib.rs", Some(true)),
    own_harness: ("uses_helper", "crates/a/tests/uses_helper.rs", Some(true)),
    unlinked_helper: ("alone", "crates/helper/src/lib.rs", Some(false)),
    sibling_harness: ("alone", "crates/a/tests/uses_helper.rs", Some(false)),
    manifest: ("alone", "crates/a/Cargo.toml", Some(true)),
    build_script: ("alone", "crates/a/build.rs", Some(true)),
}
