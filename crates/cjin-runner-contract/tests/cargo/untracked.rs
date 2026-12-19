// codechi:test rit
use super::*;
use super::review_k12::{isolated, write};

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
