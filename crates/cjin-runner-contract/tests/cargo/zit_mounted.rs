// codechi:test zit
use super::review_k12::{declaring, isolated, write};
use super::*;

const TRACKED: &[&str] = &[".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input",
    "sample/src/lib.rs", "sample/src/service.rs", "sample/src/service/service_start_tests.rs", "sample/tests/other.rs",
    "sample/src/a.rs", "sample/src/b.rs"];
const FILE: &str = "sample/src/service/service_start_tests.rs";
const CASE: &str = "r:sample/unit/sample::service::service_start_tests::integration::one_service_at_a_time_uses_a_state_dir";
const ANOTHER: &str = "r:sample/unit/sample::service::service_start_tests::integration::another_case";
const OTHER: &str = "r:sample/test/other::other_case";
const PATH_MOUNT: &str = "#[path = \"service/service_start_tests.rs\"]\n";

fn mounted(top: &Path, attribute: &str, marked: bool, fault: bool) {
    prepare(top);
    write(top, "sample/src/lib.rs", "pub mod service;\n");
    write(top, "sample/src/service.rs", &format!("pub fn answer() -> i32 {{ 42 }}\n#[cfg(test)]\n{attribute}mod service_start_tests;\n"));
    let body = if fault {
        "mod integration { #[test] fn one_service_at_a_time_uses_a_state_dir() { assert_eq!(crate::service::answer(), 42); } #[test] fn another_case() {} }\n"
    } else {
        "mod integration { #[test] fn one_service_at_a_time_uses_a_state_dir() { assert_eq!(crate::service::answer(), 42); } }\n"
    };
    write(top, FILE, &format!("{}{body}", if marked { "// codechi:test zit\n" } else { "" }));
    if fault {
        write(top, "sample/tests/other.rs", "#[test] fn other_case() {}\n");
    }
    generate_lock(top);
}

#[test]
fn listed_placement() {
    if !isolated("cargo::zit_mounted::listed_placement") { return; }
    for (mount, attribute) in [("plain", ""), ("path", PATH_MOUNT)] {
        fixture("cargo", TRACKED, |ctx| {
            mounted(ctx.evaluator.top(), attribute, true, false);
            let config = &ctx.config.runners[0];
            let case = TestCase::parse(CASE, config).unwrap();
            let store = store_memory::Memory::default();
            let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", FILE)]);
            let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
            let found = cargo.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{mount}: {e:?}"));
            assert!(found.tests.contains(&case.id), "{mount}: {:?}", found.tests);
            assert_eq!(cargo.file_of(&case).unwrap(), FILE, "{mount}: listed placement");
            assert!(cargo.is_test_module(FILE), "{mount}: test module");
            let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
            assert_eq!(kept.file_of(&case).unwrap(), FILE, "{mount}: stored placement");
        });
    }
}

fn stale_case(attribute: &str) {
    fixture("cargo", TRACKED, |ctx| {
        let top = ctx.evaluator.top();
        mounted(top, attribute, false, false);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let store = store_memory::Memory::default();
        let stale = declaring(&[("one_service_at_a_time_uses_a_state_dir", "sample/src/service.rs")]);
        let old = Cargo::new(ctx).with_build_reads(&store).with_ting(&stale);
        let found = old.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&stale);
        assert_eq!(kept.stored_file_of(&case).unwrap().as_deref(), Some("sample/src/service.rs"));
        let body = fs::read_to_string(top.join(FILE)).unwrap();
        write(top, FILE, &format!("// codechi:test zit\n{body}"));
        ctx.evaluator.forget();
        let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", FILE)]);
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        assert_eq!(cargo.file_of(&case).unwrap(), FILE);
    });
}

#[test]
fn stale_kept_placement() {
    if !isolated("cargo::zit_mounted::stale_kept_placement") { return; }
    stale_case("");
}

#[test]
fn stale_kept_placement_path() {
    if !isolated("cargo::zit_mounted::stale_kept_placement_path") { return; }
    stale_case(PATH_MOUNT);
}

#[test]
fn index_behind() {
    if !isolated("cargo::zit_mounted::index_behind") { return; }
    fixture("cargo", TRACKED, |ctx| {
        mounted(ctx.evaluator.top(), "", true, false);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let store = store_memory::Memory::default();
        let unknown = ting_fake::Fake::default();
        let old = Cargo::new(ctx).with_build_reads(&store).with_ting(&unknown);
        let found = old.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        assert_eq!(old.file_of(&case).unwrap(), "sample/src/");
        let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", FILE)]);
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        assert_eq!(cargo.file_of(&case).unwrap(), FILE);
    });
}

#[test]
fn ting_fault_keeps_nothing() {
    use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct FaultAfterPlacement(AtomicUsize);
    impl Ting for FaultAfterPlacement {
        fn test_files(&self) -> Result<Vec<TestFile>, TingError> { Err(TingError::Other("unavailable".into())) }
        fn reach(&self, _: &[String]) -> Result<Reach, TingError> { Err(TingError::Other("unavailable".into())) }
        fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { Err(TingError::Other("unavailable".into())) }
        fn declared_all(&self, names: &[String], _: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
            if self.0.fetch_add(1, Ordering::SeqCst) != 0 {
                return Err(TingError::Other("unavailable".into()));
            }
            Ok(names.iter().filter(|name| matches!(name.as_str(), "one_service_at_a_time_uses_a_state_dir" | "another_case"))
                .map(|name| (name.clone(), vec![Declaration { path: FILE.into(), qualified: name.clone() }])).collect())
        }
        fn mentioned_all(&self, _: &[String], _: &str) -> Result<BTreeMap<String, Vec<String>>, TingError> {
            Err(TingError::Other("unavailable".into()))
        }
    }

    if !isolated("cargo::zit_mounted::ting_fault_keeps_nothing") { return; }
    fixture("cargo", TRACKED, |ctx| {
        mounted(ctx.evaluator.top(), "", true, true);
        let config = &ctx.config.runners[0];
        let case = TestCase::parse(CASE, config).unwrap();
        let another = TestCase::parse(ANOTHER, config).unwrap();
        let other = TestCase::parse(OTHER, config).unwrap();
        let store = store_memory::Memory::default();
        let unready = FaultAfterPlacement(AtomicUsize::new(0));
        let old = Cargo::new(ctx).with_build_reads(&store).with_ting(&unready);
        let found = old.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        for test in [&case, &another, &other] {
            assert!(found.tests.contains(&test.id), "{}: {:?}", test.id, found.tests);
        }
        assert!(old.ting_not_ready().is_some());
        assert!(unready.0.load(Ordering::SeqCst) >= 2);
        let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", FILE), ("another_case", FILE),
            ("other_case", "sample/tests/other.rs")]);
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        for test in [&case, &another, &other] {
            assert_eq!(cargo.stored_file_of(test).unwrap(), None, "{}", test.id);
        }
        assert_eq!(cargo.file_of(&case).unwrap(), "sample/src/");
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(found.tests.contains(&case.id), "{:?}", found.tests);
        for (test, expected) in [(&case, FILE), (&another, FILE), (&other, "sample/tests/other.rs")] {
            assert_eq!(cargo.file_of(test).unwrap(), expected, "{}", test.id);
        }
    });
}

fn shared_names(known: bool) {
    fixture("cargo", TRACKED, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/src/lib.rs", "mod a; mod b;\n");
        write(top, "sample/src/a.rs", "#[test] fn it_works() {}\n");
        write(top, "sample/src/b.rs", "#[test] fn it_works() {}\n");
        generate_lock(top);
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let unknown = ting_fake::Fake::default();
        let ting = declaring(&[("it_works", "sample/src/a.rs")]);
        let first = if known { &ting } else { &unknown };
        let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
        old.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap_or_else(|e| panic!("{e:?}"));
        for (id, expected) in [("r:sample/unit/sample::a::it_works", "sample/src/a.rs"),
            ("r:sample/unit/sample::b::it_works", "sample/src/")] {
            assert!(found.tests.iter().any(|test| test == id), "{id}: {:?}", found.tests);
            assert_eq!(cargo.file_of(&TestCase::parse(id, config).unwrap()).unwrap(), expected, "{id}");
        }
    });
}

#[test]
fn shared_names_by_listing() {
    if !isolated("cargo::zit_mounted::shared_names_by_listing") { return; }
    shared_names(false);
}

#[test]
fn shared_names_placed_first() {
    if !isolated("cargo::zit_mounted::shared_names_placed_first") { return; }
    shared_names(true);
}
