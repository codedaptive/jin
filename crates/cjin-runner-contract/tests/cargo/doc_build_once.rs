// codechi:test zit
use super::*;
use super::review_k12::{isolated, write};
use std::time::{Duration, Instant};

const MANIFEST: &str = "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[dependencies]\nslow={path='slow'}\n";
const LIB: &str = "/// ```\n/// assert_eq!(sample::two(), 2);\n/// ```\npub fn two() -> i32 { slow::one() * 2 }\n\
/// ```\n/// assert_eq!(sample::three(), 3);\n/// ```\npub fn three() -> i32 { slow::one() * 3 }\n";
const DOCS: [&str; 2] = ["r:sample/doc/lib::src/lib.rs - two (line 1)", "r:sample/doc/lib::src/lib.rs - three (line 5)"];
const TRACKED: [&str; 8] = [
    ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
    "sample/slow/Cargo.toml", "sample/slow/build.rs", "sample/slow/src/lib.rs",
];

fn build_script(stamp: &Path, runs: &Path, seconds: u64) -> String {
    format!(
        "use std::io::Write;\nfn main() {{\n    println!(\"cargo:rerun-if-changed={}\");\n    \
         std::fs::OpenOptions::new().create(true).append(true).open({:?}).unwrap().write_all(b\"ran\\n\").unwrap();\n    \
         std::thread::sleep(std::time::Duration::from_secs({seconds}));\n}}\n",
        stamp.display(), runs.display()
    )
}

fn count(runs: &Path) -> usize {
    fs::read_to_string(runs).unwrap_or_default().lines().count()
}

fn workspace(top: &Path, manifest: &str, lib: &str, stamp: &Path, runs: &Path, seconds: u64) {
    prepare(top);
    write(top, "sample/Cargo.toml", manifest);
    write(top, "sample/src/lib.rs", lib);
    write(top, "sample/slow/Cargo.toml", "[package]\nname='slow'\nversion='0.1.0'\nedition='2021'\n");
    write(top, "sample/slow/build.rs", &build_script(stamp, runs, seconds));
    write(top, "sample/slow/src/lib.rs", "pub fn one() -> i32 { 1 }\n");
}

#[test]
fn a_doc_test_dependency_slower_than_the_test_limit_builds_once_under_the_build_deadline() {
    if !isolated("cargo::doc_build_once::a_doc_test_dependency_slower_than_the_test_limit_builds_once_under_the_build_deadline") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(3), Duration::from_secs(300));
    let outside = tempfile::tempdir().unwrap();
    let stamp = outside.path().join("stamp");
    let runs = outside.path().join("runs");
    fs::write(&stamp, "first").unwrap();
    fixture("cargo", &TRACKED, |ctx| {
        workspace(ctx.evaluator.top(), MANIFEST, LIB, &stamp, &runs, 4);
        generate_lock(ctx.evaluator.top());
        let config = &ctx.config.runners[0];
        let found = Cargo::new(ctx).list(&crate::listing_call(config, "sample")).unwrap();
        assert!(DOCS.iter().all(|id| found.tests.iter().any(|t| t == id)), "{:?}", found.tests);
        std::thread::sleep(Duration::from_millis(1100));
        fs::write(&stamp, "second").unwrap();
        let cargo = Cargo::new(ctx);
        let mut counts = vec![count(&runs)];
        for id in DOCS {
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}", run.why);
            assert!(!run.output.contains("Compiling slow"), "{id}: the dependency was built inside the test run");
            counts.push(count(&runs));
        }
        assert!(counts[1] > counts[0], "the changed dependency was not built before the first doc-test: {counts:?}");
        assert_eq!(counts[2], counts[1], "the second doc-test built the dependency again");
    });
}

struct Recorded<'a> {
    tracer: &'a (dyn cjin_tracer::Tracer + Sync),
    calls: std::sync::Mutex<Vec<(String, Vec<String>, Duration)>>,
}

impl cjin_tracer::Tracer for Recorded<'_> {
    fn trace(&self, program: &str, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration) -> cjin_tracer::Traced {
        self.calls.lock().unwrap().push((program.into(), args.to_vec(), limit));
        self.tracer.trace(program, args, cwd, keep, env, limit)
    }
}

fn recorded_workspace(manifest: &str, lib: &str, extra: &[(&str, &str)], check: impl FnOnce(Execution<'_>, &Recorded<'_>)) {
    let outside = tempfile::tempdir().unwrap();
    let stamp = outside.path().join("stamp");
    let runs = outside.path().join("runs");
    fs::write(&stamp, "first").unwrap();
    let mut tracked = TRACKED.to_vec();
    tracked.extend(extra.iter().map(|(file, _)| *file));
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        workspace(top, manifest, lib, &stamp, &runs, 0);
        for (file, text) in extra {
            write(top, file, text);
        }
        generate_lock(top);
        let tracer = Recorded { tracer: ctx.tracer, calls: Default::default() };
        check(Execution { tracer: &tracer, ..ctx }, &tracer);
    });
}

fn is_doc_build(args: &[String]) -> bool {
    args.starts_with(&["test".into(), "--doc".into(), "--message-format=json".into()])
}

#[test]
fn the_doc_build_is_traced_once_under_the_build_limit() {
    if !isolated("cargo::doc_build_once::the_doc_build_is_traced_once_under_the_build_limit") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(MANIFEST, LIB, &[], |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap();
        let list_return = tracer.calls.lock().unwrap().len();
        assert!(DOCS.iter().all(|id| found.tests.iter().any(|t| t == id)), "{:?}", found.tests);
        for id in DOCS {
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}", run.why);
        }
        let calls = tracer.calls.lock().unwrap();
        let builds: Vec<_> = calls.iter().enumerate().filter(|(_, (_, args, _))| is_doc_build(args)).collect();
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
fn the_listing_makes_the_only_doc_build_and_a_unit_run_adds_none() {
    if !isolated("cargo::doc_build_once::the_listing_makes_the_only_doc_build_and_a_unit_run_adds_none") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(MANIFEST, &format!("{LIB}\n#[test] fn t() {{}}\n"), &[], |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap();
        let list_return = tracer.calls.lock().unwrap().len();
        let id = "r:sample/unit/sample::t";
        assert!(found.tests.iter().any(|t| t == id), "{:?}", found.tests);
        let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        assert_eq!(run.outcome, "pass", "{id}: {}", run.why);
        let calls = tracer.calls.lock().unwrap();
        let docs: Vec<_> = calls.iter().enumerate().filter(|(_, (_, args, _))| args.starts_with(&["test".into(), "--doc".into()])).collect();
        assert_eq!(docs.len(), 1, "traced calls: {calls:?}");
        assert!(is_doc_build(&docs[0].1.1) && docs[0].0 < list_return, "traced calls: {calls:?}");
    });
}

#[test]
fn a_package_outside_the_listed_roots_gets_no_doc_build() {
    if !isolated("cargo::doc_build_once::a_package_outside_the_listed_roots_gets_no_doc_build") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    let manifest = format!("{MANIFEST}[workspace]\nmembers=['other']\ndefault-members=['.', 'other']\n");
    let other = [
        ("sample/other/Cargo.toml", "[package]\nname='other'\nversion='0.1.0'\nedition='2021'\n"),
        ("sample/other/src/lib.rs", "/// ```\n/// assert_eq!(other::elsewhere(), 4);\n/// ```\npub fn elsewhere() -> i32 { 4 }\n"),
    ];
    recorded_workspace(&manifest, LIB, &other, |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let found = Cargo::new(ctx).with_build_reads(&store).list(&crate::listing_call(config, "sample")).unwrap();
        assert!(DOCS.iter().all(|id| found.tests.iter().any(|t| t == id)), "{:?}", found.tests);
        assert!(!found.tests.iter().any(|t| t.contains("elsewhere")), "{:?}", found.tests);
        let calls = tracer.calls.lock().unwrap();
        let builds: Vec<_> = calls.iter().filter(|(_, args, _)| is_doc_build(args)).collect();
        assert_eq!(builds.len(), 1, "traced calls: {calls:?}");
    });
}

#[test]
fn no_build_is_traced_once_the_bound_has_passed() {
    if !isolated("cargo::doc_build_once::no_build_is_traced_once_the_bound_has_passed") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(MANIFEST, LIB, &[], |ctx, tracer| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        Cargo::new(ctx).with_build_reads(&store).list(&crate::listing_call(config, "sample")).unwrap();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        cargo.workspace_meta("sample", None).unwrap();
        cjin_runner::bound_invocation(Instant::now());
        let before = tracer.calls.lock().unwrap().len();
        let run = cargo.run(&TestCase::parse(DOCS[0], config).unwrap());
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls.len(), before, "traced after the bound: {:?}; run: {run:?}", &calls[before..]);
    });
}

#[test]
fn a_unit_test_after_a_doc_test_of_its_root_still_runs() {
    if !isolated("cargo::doc_build_once::a_unit_test_after_a_doc_test_of_its_root_still_runs") {
        return;
    }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(300));
    recorded_workspace(MANIFEST, &format!("{LIB}\n#[test] fn t() {{}}\n"), &[], |ctx, _| {
        let config = &ctx.config.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(&crate::listing_call(config, "sample")).unwrap();
        for id in [DOCS[0], "r:sample/unit/sample::t"] {
            assert!(found.tests.iter().any(|t| t == id), "{:?}", found.tests);
            let run = cargo.run(&TestCase::parse(id, config).unwrap()).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            assert_eq!(run.outcome, "pass", "{id}: {}", run.why);
        }
    });
}
