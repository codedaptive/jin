// codechi:test rit
use super::*;
use super::review_k12::{isolated, write};

const KIT: &str = "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\n[features]\ntest-seams=[]\n\
[[test]]\nname='main'\npath='tests/main.rs'\nrequired-features=['test-seams']\n\
[[test]]\nname='integration'\npath='tests/integration.rs'\ntest=false\nrequired-features=['test-seams']\n\
[[bin]]\nname='tool'\npath='src/bin/tool.rs'\nrequired-features=['test-seams']\n";
const APP: &str = "[package]\nname='app'\nversion='0.1.0'\nedition='2021'\n[dependencies]\nkit={path='../kit'}\n\
[dev-dependencies]\nkit={path='../kit',features=['test-seams']}\n";

#[test]
fn a_test_target_whose_features_are_off_by_default_is_never_listed_or_faulted() {
    if !isolated("cargo::required_features::a_test_target_whose_features_are_off_by_default_is_never_listed_or_faulted") {
        return;
    }
    let tracked = [
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/kit/Cargo.toml", "sample/kit/src/lib.rs",
        "sample/kit/tests/main.rs", "sample/kit/tests/integration.rs", "sample/kit/tests/plain.rs", "sample/kit/src/bin/tool.rs",
        "sample/app/Cargo.toml", "sample/app/src/lib.rs",
    ];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[workspace]\nmembers=['kit','app']\nresolver='2'\n");
        write(top, "sample/kit/Cargo.toml", KIT);
        write(top, "sample/kit/src/lib.rs", "pub fn two() -> i32 { 2 }\n");
        write(top, "sample/kit/tests/main.rs", "#[test] fn seam() { assert_eq!(kit::two(), 2); }\n");
        write(top, "sample/kit/tests/integration.rs", "#[test] fn whole() { assert_eq!(kit::two(), 2); }\n");
        write(top, "sample/kit/tests/plain.rs", "#[test] fn plain() { assert_eq!(kit::two(), 2); }\n");
        write(top, "sample/kit/src/bin/tool.rs", "fn main() {}\n#[test] fn t() { assert_eq!(kit::two(), 2); }\n");
        write(top, "sample/app/Cargo.toml", APP);
        write(top, "sample/app/src/lib.rs", "#[test] fn four() { assert_eq!(kit::two() * 2, 4); }\n");
        generate_lock(top);
        let cfg = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample/kit".into(), "sample/app".into()], program: None }],
            ..Default::default()
        };
        let ctx = Execution { config: &cfg, ..ctx };
        let config = &cfg.runners[0];
        for together in [true, false] {
            let store = store_memory::Memory::default();
            let cargo = Cargo::new(ctx).with_build_reads(&store);
            if together {
                cargo.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>(), Instant::now() + Duration::from_secs(3600));
            }
            let found = cargo.list(&crate::listing_call(config, "sample/kit")).unwrap_or_else(|e| panic!("together {together}: {e:?}"));
            assert_eq!(found.tests, ["r:sample/kit/test/plain::plain"], "together {together}");
            assert_eq!(found.needs_features, ["kit::main", "kit::tool"], "together {together}");
            assert_passed(&cargo.run(&TestCase::parse("r:sample/kit/test/plain::plain", config).unwrap()).unwrap());
            for id in ["r:sample/kit/test/main::seam", "r:sample/kit/unit/tool::t"] {
                let stored = cargo.run(&TestCase::parse(id, config).unwrap());
                assert!(matches!(&stored, Err(RunError::Gone { message }) if message.contains(id) && message.contains("off by default")),
                    "together {together}: {stored:?}");
            }
        }
    });
}
