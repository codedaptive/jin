// codechi:test zit
use super::review_k12::{declaring, isolated, write};
use super::*;
use cjin_runner::Runner;

const TRACKED: &[&str] = &[
    ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input",
    "sample/src/lib.rs", "sample/src/x_tests.rs",
];
const FILE: &str = "sample/src/x_tests.rs";
const CASE: &str = "r:sample/unit/sample::tests::it_works";
const BODY: &str = "#[test] fn it_works() { assert_eq!(crate::answer(), 42); }\n";

const LINE: &str = "// codechi:test zit\n";

fn holder_after_edit(row: &str, before: &str, after: &str, held: bool) {
    fixture("cargo", TRACKED, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn answer() -> i32 { 42 }\n#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\n");
        write(top, FILE, before);
        generate_lock(top);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let store = store_memory::Memory::default();
        let ting = declaring(&[("it_works", FILE)]);
        let listed = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = listed.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{row}: {e:?}"));
        assert!(found.tests.contains(&case.id), "{row}: {:?}", found.tests);
        assert_eq!(listed.file_of(&case).unwrap(), FILE, "{row}: listed placement");
        write(top, FILE, after);
        ctx.evaluator.forget();
        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        assert_eq!(kept.file_of(&case).unwrap(), "sample/src/", "{row}: stale listing");
        assert_eq!(kept.holder_of(&case).as_deref(), held.then_some(FILE), "{row}: holder");
    });
}

#[test]
fn a_level_line_alone_keeps_the_holder() {
    if !isolated("cargo::holder_after_edit::a_level_line_alone_keeps_the_holder") { return; }
    holder_after_edit("level line alone", BODY, &format!("{LINE}{BODY}"), true);
}

#[test]
fn a_body_edit_beside_the_level_line_keeps_the_listing_stale() {
    if !isolated("cargo::holder_after_edit::a_body_edit_beside_the_level_line_keeps_the_listing_stale") { return; }
    holder_after_edit("body edit", BODY, &format!("{LINE}{BODY}#[test] fn also() {{}}\n"), false);
}

#[test]
fn a_removed_level_line_keeps_the_holder() {
    if !isolated("cargo::holder_after_edit::a_removed_level_line_keeps_the_holder") { return; }
    holder_after_edit("level line removed", &format!("{LINE}{BODY}"), BODY, true);
}

#[test]
fn a_holder_whose_line_is_removed_still_runs_its_tests() {
    if !isolated("cargo::holder_after_edit::a_holder_whose_line_is_removed_still_runs_its_tests") { return; }
    fixture("cargo", TRACKED, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn answer() -> i32 { 42 }\n#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\n");
        write(top, FILE, &format!("{LINE}{BODY}"));
        generate_lock(top);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let store = store_memory::Memory::default();
        let ting = declaring(&[("it_works", FILE)]);
        let listed = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = listed.list(&crate::listing_call(config, "sample")).unwrap();
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        assert_eq!(listed.file_of(&case).unwrap(), FILE);
        assert!(cjin_runner::header_declaration(&fs::read(top.join(FILE)).unwrap()).is_some());
        assert_eq!(listed.run(&case).unwrap().outcome, "pass");
        write(top, FILE, BODY);
        ctx.evaluator.forget();
        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        assert_eq!(kept.holder_of(&case).as_deref(), Some(FILE));
        assert!(cjin_runner::header_declaration(&fs::read(top.join(FILE)).unwrap()).is_none());
        assert_eq!(kept.run(&case).unwrap().outcome, "pass");
    });
}

#[test]
fn a_changed_level_line_keeps_the_holder() {
    if !isolated("cargo::holder_after_edit::a_changed_level_line_keeps_the_holder") { return; }
    holder_after_edit("level line changed", &format!("{LINE}{BODY}"), &format!("// codechi:test zut\n{BODY}"), true);
}
