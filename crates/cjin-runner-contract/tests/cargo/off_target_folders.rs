// codechi:test zit
use super::*;
use super::review_k12::{isolated, write};
use std::collections::BTreeMap;

#[test]
fn a_file_under_an_off_target_is_named_with_its_folder() {
    if !isolated("cargo::off_target_folders::a_file_under_an_off_target_is_named_with_its_folder") {
        return;
    }
    let tracked = [
        ".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input", "sample/src/lib.rs",
        "sample/kit/Cargo.toml", "sample/kit/src/lib.rs", "sample/kit/tests/main.rs", "sample/kit/tests/lookback.rs",
        "sample/kit/tests/plain.rs",
    ];
    fixture("cargo", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        prepare(top);
        write(top, "sample/Cargo.toml", "[workspace]\nmembers=['kit']\nresolver='2'\n");
        write(top, "sample/kit/Cargo.toml", "[package]\nname='kit'\nversion='0.1.0'\nedition='2021'\nautotests=false\n\
[features]\nseams=[]\n\
[[test]]\nname='main'\npath='tests/main.rs'\nrequired-features=['seams']\n\
[[test]]\nname='plain'\npath='tests/plain.rs'\n");
        write(top, "sample/kit/src/lib.rs", "pub fn two() -> i32 { 2 }\n");
        write(top, "sample/kit/tests/main.rs", "mod lookback;\n");
        write(top, "sample/kit/tests/lookback.rs", "// codechi:test zut\n#[test] fn looks_back() { assert_eq!(kit::two(), 2); }\n");
        write(top, "sample/kit/tests/plain.rs", "#[test] fn plain() { assert_eq!(kit::two(), 2); }\n");
        generate_lock(top);
        let cfg = JinConfig {
            runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample/kit".into()], program: None }],
            ..Default::default()
        };
        let ctx = Execution { config: &cfg, ..ctx };
        let config = &cfg.runners[0];
        let store = store_memory::Memory::default();
        let cargo = Cargo::new(ctx).with_build_reads(&store);
        let found = cargo.list(&crate::listing_call(config, "sample/kit")).unwrap();
        assert_eq!(found.tests, ["r:sample/kit/test/plain::plain"]);
        assert_eq!(found.needs_features, ["kit::main"]);
        assert_eq!(found.needs_features_folders, BTreeMap::from([("kit::main".to_string(), "sample/kit/tests".to_string())]));
        assert!(cjin_cases::path_within(&found.needs_features_folders["kit::main"], "sample/kit/tests/lookback.rs"));
    });
}
