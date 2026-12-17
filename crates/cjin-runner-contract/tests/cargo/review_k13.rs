// codechi:test rit
//! The k13 review's Cargo placement items (list two) met at the runner, on a real package built by Cargo and a Ting
//! with fixed answers.
use super::review_k12::{declaring, file_of, isolated, visible, write};
use super::*;

/// Item 2a (k13 review, list two; ruling 81): two tests of one harness share the name `it_works`, one written in
/// `a.rs`, the other made by a macro in `b.rs`, which Ting does not see. Ting declares the name in `a.rs` alone. The
/// test of `a.rs` is placed there, where its module path leads; the test of `b.rs` is never placed in `a.rs` by the
/// name: it belongs to its target as a whole.
#[test]
fn two_tests_of_one_name_in_one_harness_are_never_placed_by_the_name() {
    if !isolated("cargo::review_k13::two_tests_of_one_name_in_one_harness_are_never_placed_by_the_name") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub mod a;\npub mod b;\n");
        write(top, "sample/src/a.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn it_works() {\n        \
            assert_eq!(super::one(), 1);\n    }\n}\n");
        write(top, "sample/src/b.rs", "macro_rules! check {\n    ($name:ident) => {\n        #[test]\n        fn $name() {\n            \
            assert_eq!(super::two(), 2);\n        }\n    };\n}\n\npub fn two() -> i32 {\n    2\n}\n\n#[cfg(test)]\nmod tests {\n    check!(it_works);\n}\n");
        let config = &ctx.config.runners[0];
        let visible = visible(top);
        let ting = declaring(&[("it_works", "sample/src/a.rs")]);
        let cargo = Cargo::new(ctx, &visible).with_ting(&ting);
        let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
        let (a, b) = ("r:sample/unit/sample::a::tests::it_works", "r:sample/unit/sample::b::tests::it_works");
        assert!(found.tests.iter().any(|t| t == a) && found.tests.iter().any(|t| t == b), "{:?}", found.tests);
        assert_eq!(file_of(&cargo, config, a), "sample/src/a.rs");
        assert_eq!(file_of(&cargo, config, b), "sample/src/", "a test was placed by a name another test of its harness shares");
    });
}

/// Item 2b (k13 review, list two; ruling 77): a test module of any name, in a file of its own, is known by what
/// compiled it when tests are only listed (`cjin init`), for a library and for a program alike, though the package has
/// no `tests/` target whose build would compile the library and the program on their own.
#[test]
fn a_test_module_of_any_name_is_known_when_tests_are_only_listed() {
    if !isolated("cargo::review_k13::a_test_module_of_any_name_is_known_when_tests_are_only_listed") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[cfg(test)]\nmod checks;\n");
        write(top, "sample/src/checks.rs", "#[test]\nfn one_apart() {\n    assert_eq!(crate::one(), 1);\n}\n");
        let config = &ctx.config.runners[0];
        let ting = declaring(&[("one_apart", "sample/src/checks.rs"), ("tool_apart", "sample/src/bin/tool/tool_checks.rs")]);
        let listed = |modules: &[&str], code: &[&str]| {
            let visible = visible(top);
            let cargo = Cargo::new(ctx, &visible).listing_only().with_ting(&ting);
            cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
            for module in modules {
                assert!(cargo.is_test_module(module), "{module} holds a test module alone, yet is not known as one");
            }
            for file in code {
                assert!(!cargo.is_test_module(file), "{file} is known as a test module");
            }
        };
        listed(&["sample/src/checks.rs"], &["sample/src/lib.rs"]);
        write(top, "sample/src/bin/tool/main.rs", "fn main() {}\n\n#[cfg(test)]\nmod tool_checks;\n");
        write(top, "sample/src/bin/tool/tool_checks.rs", "#[test]\nfn tool_apart() {\n    assert_eq!(sample::one(), 1);\n}\n");
        ctx.evaluator.forget();
        listed(&["sample/src/checks.rs", "sample/src/bin/tool/tool_checks.rs"], &["sample/src/lib.rs", "sample/src/bin/tool/main.rs"]);
    });
}

/// Item 2c (k13 review, list two): before k13 a program's own tests had the ids a library's have
/// (`<root>/unit/<program>`). A test stored under such an id, its program `tool` named by no library of the package,
/// is the program's test: placed in the program's file and run in its harness, never placed in `src` nor lost. An old
/// id naming the library stays the library's.
#[test]
fn a_program_test_stored_under_its_old_id_is_placed_and_run_as_the_programs() {
    if !isolated("cargo::review_k13::a_program_test_stored_under_its_old_id_is_placed_and_run_as_the_programs") {
        return;
    }
    fixture("cargo", &[], |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn one() -> i32 {\n    1\n}\n\n#[test]\nfn in_lib() {\n    assert_eq!(one(), 1);\n}\n");
        write(top, "sample/src/bin/tool.rs", "fn main() {}\n\n#[test]\nfn in_tool() {\n    assert_eq!(sample::one(), 1);\n}\n");
        let config = &ctx.config.runners[0];
        let visible = visible(top);
        let ting = declaring(&[("in_lib", "sample/src/lib.rs"), ("in_tool", "sample/src/bin/tool.rs")]);
        let cargo = Cargo::new(ctx, &visible).with_ting(&ting);
        let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.iter().any(|t| t == "r:sample/bin/tool::in_tool"), "{:?}", found.tests);
        let old = "r:sample/unit/tool::in_tool";
        assert_eq!(file_of(&cargo, config, old), "sample/src/bin/tool.rs", "a program's test under its old id was misplaced");
        assert_passed(&cargo.run(&TestCase::parse(old, config).unwrap()).unwrap_or_else(|e| panic!("a program's test under its old id was lost: {e:?}")));
        assert_eq!(file_of(&cargo, config, "r:sample/unit/sample::in_lib"), "sample/src/lib.rs");
    });
}
