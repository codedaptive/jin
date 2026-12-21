// codechi:test zit
use super::review_k12::{isolated, write};
use super::*;

fn listed(name: &str, body: impl FnOnce(&Cargo<'_>, &dyn Fn(&str) -> TestCase)) {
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
        write(top, "crates/a/tests/uses_helper.rs", "#[test] fn uses_helper() { assert_eq!(helper::two(), 2); }\n#[test] fn uses_helper_again() {}\n");
        write(top, "crates/a/tests/alone.rs", "#[test] fn alone() {}\n");
        write(top, "crates/helper/Cargo.toml", "[package]\nname = 'helper'\nversion = '0.1.0'\nedition = '2021'\n");
        write(top, "crates/helper/src/lib.rs", "pub fn two() -> i32 { 2 }\n");
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let ting = ting_fake::Fake::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = cargo.list(&crate::listing_call(config, "crates/a")).unwrap_or_else(|e| panic!("{e:?}"));
        let case = |test: &str| {
            let id = found.tests.iter().find(|id| id.ends_with(&format!("::{test}")))
                .unwrap_or_else(|| panic!("{test}: {:?}", found.tests));
            TestCase::parse(id, config).unwrap()
        };
        body(&cargo, &case);
    });
}

fn builds_from(name: &str, test: &str, file: &str, expected: Option<bool>) {
    listed(name, |cargo, case| {
        let case = case(test);
        assert_eq!(Runner::builds_from(cargo, &case, file), expected, "{}: {file}", case.id);
    });
}

#[test]
fn one_target_and_file_answer_the_same_between_other_calls() {
    listed("cargo::builds_from::one_target_and_file_answer_the_same_between_other_calls", |cargo, case| {
        let helper = "crates/helper/src/lib.rs";
        let (uses, again, alone) = (case("uses_helper"), case("uses_helper_again"), case("alone"));
        let answer = same_answer_between_other_calls(cargo, (&uses, helper), &[
            (&alone, helper), (&uses, "crates/a/tests/uses_helper.rs"), (&again, "crates/a/Cargo.toml"), (&alone, "crates/a/build.rs"),
        ]);
        assert_eq!(answer, Some(true));
        assert_eq!(Runner::builds_from(cargo, &again, helper), Some(true));
    });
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
