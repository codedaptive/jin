// codechi:test zit
use super::*;
use super::review_k12::{isolated, write};
use std::time::Duration;

const MANIFEST: &str = "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[dependencies]\nslow={path='slow'}\n";
const LIB: &str = "/// ```\n/// assert_eq!(sample::two(), 2);\n/// ```\npub fn two() -> i32 { slow::one() * 2 }\n\
/// ```\n/// assert_eq!(sample::three(), 3);\n/// ```\npub fn three() -> i32 { slow::one() * 3 }\n";
const DOCS: [&str; 2] = ["r:sample/doc/lib::src/lib.rs - two (line 1)", "r:sample/doc/lib::src/lib.rs - three (line 5)"];

fn build_script(stamp: &Path, runs: &Path) -> String {
    format!(
        "use std::io::Write;\nfn main() {{\n    println!(\"cargo:rerun-if-changed={}\");\n    \
         std::fs::OpenOptions::new().create(true).append(true).open({:?}).unwrap().write_all(b\"ran\\n\").unwrap();\n    \
         std::thread::sleep(std::time::Duration::from_secs(8));\n}}\n",
        stamp.display(), runs.display()
    )
}

fn count(runs: &Path) -> usize {
    fs::read_to_string(runs).unwrap_or_default().lines().count()
}

#[test]
fn a_doc_test_dependency_slower_than_the_test_limit_builds_once_under_the_build_deadline() {
    if !isolated("cargo::doc_build_once::a_doc_test_dependency_slower_than_the_test_limit_builds_once_under_the_build_deadline") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(5), Duration::from_secs(300));
    let outside = tempfile::tempdir().unwrap();
    let stamp = outside.path().join("stamp");
    let runs = outside.path().join("runs");
    fs::write(&stamp, "first").unwrap();
    let tracked = [
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
        "sample/slow/Cargo.toml", "sample/slow/build.rs", "sample/slow/src/lib.rs",
    ];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", MANIFEST);
        write(top, "sample/src/lib.rs", LIB);
        write(top, "sample/slow/Cargo.toml", "[package]\nname='slow'\nversion='0.1.0'\nedition='2021'\n");
        write(top, "sample/slow/build.rs", &build_script(&stamp, &runs));
        write(top, "sample/slow/src/lib.rs", "pub fn one() -> i32 { 1 }\n");
        let config = &ctx.config.runners[0];
        let cargo = Cargo::new(ctx);
        let found = cargo.list(config, "sample").unwrap();
        assert!(DOCS.iter().all(|id| found.tests.iter().any(|t| t == id)), "{:?}", found.tests);
        std::thread::sleep(Duration::from_millis(1100));
        fs::write(&stamp, "second").unwrap();
        let before = count(&runs);
        for id in DOCS {
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}\n{}", run.why, run.output);
            assert!(!run.output.contains("Compiling slow"), "{id}: the dependency was built inside the test run\n{}", run.output);
        }
        assert_eq!(count(&runs) - before, 1, "the doc-test build of sample ran once for both doc-tests");
    });
}

struct Recorded<'a> {
    tracer: &'a (dyn cjin_tracer::Tracer + Sync),
    calls: std::sync::Mutex<Vec<(String, Vec<String>, Duration)>>,
}

impl cjin_tracer::Tracer for Recorded<'_> {
    fn trace(&self, program: &str, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration, tools: Option<&Path>) -> cjin_tracer::Traced {
        self.calls.lock().unwrap().push((program.into(), args.to_vec(), limit));
        self.tracer.trace(program, args, cwd, keep, env, limit, tools)
    }
}

fn recorded_workspace(lib: &str, check: impl FnOnce(Execution<'_>, &Recorded<'_>)) {
    let outside = tempfile::tempdir().unwrap();
    let stamp = outside.path().join("stamp");
    let runs = outside.path().join("runs");
    fs::write(&stamp, "first").unwrap();
    let tracked = [
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
        "sample/slow/Cargo.toml", "sample/slow/build.rs", "sample/slow/src/lib.rs",
    ];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", MANIFEST);
        write(top, "sample/src/lib.rs", lib);
        write(top, "sample/slow/Cargo.toml", "[package]\nname='slow'\nversion='0.1.0'\nedition='2021'\n");
        write(top, "sample/slow/build.rs", &build_script(&stamp, &runs));
        write(top, "sample/slow/src/lib.rs", "pub fn one() -> i32 { 1 }\n");
        let tracer = Recorded { tracer: ctx.tracer, calls: Default::default() };
        check(Execution { tracer: &tracer, ..ctx }, &tracer);
    });
}

#[test]
fn the_doc_build_is_traced_once_under_the_build_limit() {
    if !isolated("cargo::doc_build_once::the_doc_build_is_traced_once_under_the_build_limit") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(LIB, |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(config, "sample").unwrap();
        let list_return = tracer.calls.lock().unwrap().len();
        assert!(DOCS.iter().all(|id| found.tests.iter().any(|t| t == id)), "{:?}", found.tests);
        for id in DOCS {
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}\n{}", run.why, run.output);
        }
        let calls = tracer.calls.lock().unwrap();
        let builds: Vec<_> = calls.iter().enumerate().filter(|(_, (_, args, _))| {
            args.starts_with(&["test".into(), "--doc".into(), "--message-format=json".into()])
        }).collect();
        assert_eq!(builds.len(), 1, "traced calls: {calls:?}");
        assert!(builds[0].0 < list_return, "traced calls: {calls:?}; list returned after {list_return} calls");
        assert_eq!(builds[0].1.2, Duration::from_secs(300));
        let doc_runs: Vec<_> = calls.iter().enumerate().filter(|(_, (_, args, _))| {
            args.starts_with(&["test".into(), "--doc".into(), "--manifest-path".into()])
        }).collect();
        assert_eq!(doc_runs.len(), 2, "traced calls: {calls:?}");
        assert!(doc_runs.iter().all(|(index, _)| *index > builds[0].0), "traced calls: {calls:?}");
    });
}

#[test]
fn a_package_with_no_selected_doc_test_gets_no_doc_build() {
    if !isolated("cargo::doc_build_once::a_package_with_no_selected_doc_test_gets_no_doc_build") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(&format!("{LIB}\n#[test] fn t() {{}}\n"), |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(config, "sample").unwrap();
        let id = "r:sample/unit/sample::t";
        assert!(found.tests.iter().any(|t| t == id), "{:?}", found.tests);
        tracer.calls.lock().unwrap().clear();
        let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        assert_eq!(run.outcome, "pass", "{id}: {}\n{}", run.why, run.output);
        let calls = tracer.calls.lock().unwrap();
        assert!(!calls.iter().any(|(_, args, _)| args.starts_with(&["test".into(), "--doc".into()])), "traced calls: {calls:?}");
    });
}

#[test]
fn a_unit_test_after_a_doc_test_of_its_root_still_runs() {
    if !isolated("cargo::doc_build_once::a_unit_test_after_a_doc_test_of_its_root_still_runs") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(&format!("{LIB}\n#[test] fn t() {{}}\n"), |ctx, _| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(config, "sample").unwrap();
        for id in [DOCS[0], "r:sample/unit/sample::t"] {
            assert!(found.tests.iter().any(|t| t == id), "{:?}", found.tests);
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}\n{}", run.why, run.output);
        }
    });
}
