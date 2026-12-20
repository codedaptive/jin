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

fn holder_after_edit(body_edit: bool) {
    let row = if body_edit { "body edit" } else { "level line alone" };
    fixture("cargo", TRACKED, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "pub fn answer() -> i32 { 42 }\n#[cfg(test)]\n#[path = \"x_tests.rs\"]\nmod tests;\n");
        write(top, FILE, BODY);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let store = store_memory::Memory::default();
        let ting = declaring(&[("it_works", FILE)]);
        let listed = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = listed.list(config, "sample").unwrap_or_else(|e| panic!("{row}: {e:?}"));
        assert!(found.tests.contains(&case.id), "{row}: {:?}", found.tests);
        assert_eq!(listed.file_of(&case).unwrap(), FILE, "{row}: listed placement");
        let extra = if body_edit { "#[test] fn also() {}\n" } else { "" };
        write(top, FILE, &format!("// codechi:test zit\n{BODY}{extra}"));
        ctx.evaluator.forget();
        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        assert_eq!(kept.file_of(&case).unwrap(), "sample/src/", "{row}: stale listing");
        assert_eq!(kept.holder_of(&case).as_deref(), if body_edit { None } else { Some(FILE) }, "{row}: holder");
    });
}

#[test]
fn a_level_line_alone_keeps_the_holder() {
    if !isolated("cargo::holder_after_edit::a_level_line_alone_keeps_the_holder") { return; }
    holder_after_edit(false);
}

#[test]
fn a_body_edit_beside_the_level_line_keeps_the_listing_stale() {
    if !isolated("cargo::holder_after_edit::a_body_edit_beside_the_level_line_keeps_the_listing_stale") { return; }
    holder_after_edit(true);
}
