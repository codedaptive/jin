// codechi:test rit
use super::*;
use super::review_k12::{isolated, write};

fn check_dependency(extra: &[&str], input: &str, rounds: usize, sources: impl FnOnce(&Path)) {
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
        sources(top);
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
            let cargo = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
            cargo.prebuild_cargo(&["sample/app".into()]);
            let found = cargo.list(config, "sample/app").unwrap_or_else(|e| panic!("round {round}: {e:?}"));
            assert!(found.tests.iter().any(|test| test == id), "round {round}: {:?}", found.tests);
            assert!(found.rows.iter().any(|row| row.kind == WT && row.name == input), "round {round}: {:?}", found.rows);
            let error = cargo.run(&case).unwrap_err();
            assert!(format!("{error:?}").contains(&format!("dep reads {input}")), "round {round}: {error:?}");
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
        let cfg = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample/a".into(), "sample/b".into()], program: None }],
            ..Default::default()
        };
        let ctx = Execution { config: &cfg, ..ctx };
        let config = &cfg.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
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
        assert_passed(&cargo.run(&a).unwrap_or_else(|error| panic!("sample/a: {error:?}")));
        let b = TestCase::parse("r:sample/b/unit/b::t", config).unwrap();
        let error = cargo.run(&b).unwrap_err();
        assert!(format!("{error:?}").contains("b reads sample/b/local, which git does not track"), "{error:?}");
    });
}
