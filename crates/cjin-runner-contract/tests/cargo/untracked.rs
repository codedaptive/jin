// codechi:test rit
use super::*;
use super::review_k12::{isolated, write};

fn dependency_workspace(extra: &[&str], check: impl FnOnce(Execution<'_>)) {
    let mut tracked = vec![
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
        "sample/dep/Cargo.toml", "sample/dep/src/lib.rs", "sample/app/Cargo.toml", "sample/app/src/lib.rs",
    ];
    tracked.extend_from_slice(extra);
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[workspace]\nmembers=['dep','app']\nresolver='2'\n");
        write(top, "sample/dep/Cargo.toml", "[package]\nname='dep'\nversion='0.1.0'\nedition='2021'\n");
        write(top, "sample/app/Cargo.toml", "[package]\nname='app'\nversion='0.1.0'\nedition='2021'\n[dependencies]\ndep={path='../dep'}\n");
        check(ctx);
    });
}

fn check_dependency(extra: &[&str], input: &str, rounds: usize, sources: impl FnOnce(&Path)) {
    dependency_workspace(extra, |ctx| {
        sources(ctx.evaluator.top());
        generate_lock(ctx.evaluator.top());
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let cfg = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample/app".into()], program: None }],
            ..Default::default()
        };
        let ctx = Execution { config: &cfg, ..ctx };
        let config = &cfg.runners[0];
        let store = store_memory::Memory::default();
        let id = "r:sample/app/unit/app::t";
        let case = TestCase::parse(id, config).unwrap();
        for round in 1..=rounds {
            let cargo = Cargo::new(ctx).with_build_reads(&store);
            cargo.prebuild_cargo(&["sample/app".into()]);
            let found = cargo.list(config, "sample/app").unwrap_or_else(|e| panic!("round {round}: {e:?}"));
            assert!(found.tests.iter().any(|test| test == id), "round {round}: {:?}", found.tests);
            assert!(found.rows.iter().any(|row| row.kind == WT && row.name == input), "round {round}: {:?}", found.rows);
            let fresh = Cargo::new(ctx).with_build_reads(&store);
            assert_eq!(fresh.builds_from(&case, "sample/app/src/lib.rs"), None, "round {round}");
            let run = cargo.run(&case).unwrap();
            assert_passed(&run);
            assert_eq!(run.untracked, [input], "round {round}");
        }
    });
}

#[test]
fn a_dependency_build_script_read_reaches_its_dependent() {
    if !isolated("cargo::untracked::a_dependency_build_script_read_reaches_its_dependent") {
        return;
    }
    check_dependency(&["sample/dep/build.rs"], "sample/dep/cfg.txt", 1, |top| {
        write(top, "sample/dep/build.rs", r#"fn main() {
    let text = std::fs::read_to_string("cfg.txt").unwrap();
    let out = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out}/gen.rs"), format!("pub const CFG: &str = {text:?};")).unwrap();
    println!("cargo:rerun-if-changed=cfg.txt");
}
"#);
        write(top, "sample/dep/cfg.txt", "x");
        write(top, "sample/dep/src/lib.rs", r#"include!(concat!(env!("OUT_DIR"), "/gen.rs"));"#);
        write(top, "sample/app/src/lib.rs", r#"#[test] fn t() { assert_eq!(dep::CFG, "x"); }"#);
    });
}

#[test]
fn a_dependency_untracked_read_is_named_on_each_call() {
    if !isolated("cargo::untracked::a_dependency_untracked_read_is_named_on_each_call") {
        return;
    }
    check_dependency(&[], "sample/dep/local", 2, |top| {
        write(top, "sample/dep/local", "x");
        write(top, "sample/dep/src/lib.rs", r#"pub const L: &str = include_str!("../local");"#);
        write(top, "sample/app/src/lib.rs", r#"#[test] fn t() { assert_eq!(dep::L, "x"); }"#);
    });
}

struct Builds<'a> {
    tracer: &'a (dyn cjin_tracer::Tracer + Sync),
    compiled_dep: std::sync::Mutex<Vec<bool>>,
}

impl cjin_tracer::Tracer for Builds<'_> {
    fn trace(&self, program: &std::ffi::OsStr, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: std::time::Duration, tools: Option<&Path>) -> cjin_tracer::Traced {
        let trace = self.tracer.trace(program, args, cwd, keep, env, limit, tools);
        if args.first().is_some_and(|arg| arg == "build") {
            let compiled = trace.processes.values().any(|process| process.paths.iter().any(|(path, kind)| {
                *kind == WT && (path.ends_with("sample/dep/local") || path.ends_with("sample/dep/build.rs"))
            }));
            self.compiled_dep.lock().unwrap().push(compiled);
        }
        trace
    }
}

#[test]
fn a_held_prior_names_its_reader_without_a_rebuild() {
    if !isolated("cargo::untracked::a_held_prior_names_its_reader_without_a_rebuild") {
        return;
    }
    held_prior_after(false, &[true, false], &["sample/Package.resolved", "sample/dep/local"]);
}

#[test]
fn an_untracked_lock_file_gone_before_the_call_rebuilds_the_held_build() {
    if !isolated("cargo::untracked::an_untracked_lock_file_gone_before_the_call_rebuilds_the_held_build") {
        return;
    }
    held_prior_after(true, &[true, false, true], &["sample/dep/local"]);
}

fn held_prior_after(lock_gone: bool, compiled_dep: &[bool], untracked: &[&str]) {
    dependency_workspace(&["sample/dep/build.rs", "sample/other/Cargo.toml", "sample/other/src/lib.rs"], |ctx| {
        let top = ctx.evaluator.top();
        write(top, "sample/Cargo.toml", "[workspace]\nmembers=['dep','app','other']\nresolver='2'\n");
        write(top, "sample/other/Cargo.toml", "[package]\nname='other'\nversion='0.1.0'\nedition='2021'\n[dependencies]\ndep={path='../dep'}\n");
        write(top, "sample/dep/build.rs", r#"fn main() {
    let _ = std::fs::read_to_string("../Package.resolved");
    let out = std::env::var("OUT_DIR").unwrap();
    std::fs::write(format!("{out}/gen.rs"), "pub const G: i32 = 1;").unwrap();
    println!("cargo:rerun-if-changed=build.rs");
}
"#);
        write(top, "sample/Package.resolved", "pin");
        write(top, "sample/dep/local", "x");
        write(top, "sample/dep/src/lib.rs", r#"include!(concat!(env!("OUT_DIR"), "/gen.rs"));
            pub const L: &str = include_str!("../local");
            #[test] fn t() { assert_eq!((G, L), (1, "x")); }"#);
        for package in ["other", "app"] {
            write(top, &format!("sample/{package}/src/lib.rs"), r#"#[test] fn t() { assert_eq!((dep::G, dep::L), (1, "x")); }"#);
        }
        generate_lock(ctx.evaluator.top());
        let cfg = JinConfig {
            runners: vec![RunnerConfig {
                name: "r".into(), kind: "cargo".into(), program: None,
                roots: vec!["sample/dep".into(), "sample/app".into(), "sample/other".into()],
            }],
            ..Default::default()
        };
        let builds = Builds { tracer: ctx.tracer, compiled_dep: Default::default() };
        let ctx = Execution { config: &cfg, tracer: &builds, ..ctx };
        let config = &cfg.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        cargo.prebuild_cargo(&["sample/other".into()]);
        let other = TestCase::parse("r:sample/other/unit/other::t", config).unwrap();
        let run = cargo.run(&other).unwrap();
        assert_passed(&run);
        assert!(run.untracked.iter().any(|file| file == "sample/dep/local"));
        assert_eq!(*builds.compiled_dep.lock().unwrap(), [true]);

        if lock_gone {
            fs::remove_file(top.join("sample/Package.resolved")).unwrap();
        }
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        cargo.prebuild_cargo(&["sample/app".into()]);
        let found = cargo.list(config, "sample/app").unwrap();
        assert!(found.tests.iter().any(|t| t == "r:sample/app/unit/app::t"), "{:?}", found.tests);
        assert!(found.uncollected.is_empty(), "{:?}", found.uncollected);
        let app = TestCase::parse("r:sample/app/unit/app::t", config).unwrap();
        let run = cargo.run(&app).unwrap();
        assert_passed(&run);
        assert_eq!(*builds.compiled_dep.lock().unwrap(), compiled_dep);
        let mut named = run.untracked.clone();
        named.sort();
        assert_eq!(named.iter().map(String::as_str).collect::<Vec<_>>(), untracked);
        assert!(found.rows.iter().any(|row| row.kind == WT && row.name == "sample/dep/local"), "{:?}", found.rows);
        if lock_gone {
            assert!(found.rows.iter().any(|row| row.kind == WT && row.name == "sample/Package.resolved" && row.hash == cjin_rows::ABSENT), "{:?}", found.rows);
        }

        if lock_gone {
            write(top, "sample/Package.resolved", "pin");
            tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
            cargo.prebuild_cargo(&["sample/app".into()]);
            let found = cargo.list(config, "sample/app").unwrap();
            assert!(found.tests.iter().any(|t| t == "r:sample/app/unit/app::t"), "{:?}", found.tests);
            assert!(found.uncollected.is_empty(), "{:?}", found.uncollected);
            let run = cargo.run(&app).unwrap();
            assert_passed(&run);
            assert_eq!(*builds.compiled_dep.lock().unwrap(), [true, false, true, false, true]);
            let mut named = run.untracked.clone();
            named.sort();
            assert_eq!(named.iter().map(String::as_str).collect::<Vec<_>>(), ["sample/Package.resolved", "sample/dep/local"]);
        }
    });
}

#[test]
fn untracked_build_reads_are_scoped_to_the_package() {
    if !isolated("cargo::untracked::untracked_build_reads_are_scoped_to_the_package") {
        return;
    }
    let tracked = [
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
        "sample/a/Cargo.toml", "sample/a/src/lib.rs", "sample/b/Cargo.toml", "sample/b/src/lib.rs",
    ];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[workspace]\nmembers=['a','b']\nresolver='2'\n");
        for package in ["a", "b"] {
            write(top, &format!("sample/{package}/Cargo.toml"), &format!("[package]\nname='{package}'\nversion='0.1.0'\nedition='2021'\n"));
        }
        write(top, "sample/a/src/lib.rs", "#[test] fn t() {}\n");
        write(top, "sample/b/src/lib.rs", "pub const L: &str = include_str!(\"../local\");\n#[test] fn t() { assert!(!L.is_empty()); }\n");
        write(top, "sample/b/local", "local\n");
        generate_lock(ctx.evaluator.top());
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let cfg = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample/a".into(), "sample/b".into()], program: None }],
            ..Default::default()
        };
        let ctx = Execution { config: &cfg, ..ctx };
        let config = &cfg.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        cargo.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>());
        for (root, id, has_local) in [
            ("sample/a", "r:sample/a/unit/a::t", false),
            ("sample/b", "r:sample/b/unit/b::t", true),
        ] {
            let found = cargo.list(config, root).unwrap_or_else(|e| panic!("{root}: {e:?}"));
            assert!(found.tests.iter().any(|test| test == id), "{root}: {:?}", found.tests);
            assert_eq!(found.rows.iter().any(|row| row.kind == WT && row.name == "sample/b/local"), has_local, "{root}: {:?}", found.rows);
        }
        let a = TestCase::parse("r:sample/a/unit/a::t", config).unwrap();
        let run = cargo.run(&a).unwrap();
        assert_passed(&run);
        assert!(run.untracked.is_empty());
        let b = TestCase::parse("r:sample/b/unit/b::t", config).unwrap();
        let run = cargo.run(&b).unwrap();
        assert_passed(&run);
        assert_eq!(run.untracked, ["sample/b/local"]);
        let fresh = Cargo::new(ctx).with_build_reads(&store);
        assert_eq!(fresh.builds_from(&a, "sample/a/src/lib.rs"), Some(true));
        assert_eq!(fresh.builds_from(&b, "sample/b/src/lib.rs"), None);
    });
}
