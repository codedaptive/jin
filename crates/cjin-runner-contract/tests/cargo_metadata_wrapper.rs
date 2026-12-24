// codechi:test rit
#![cfg(unix)]
#[path = "python/fixture.rs"]
mod fixture;
use cjin_execution::Execution;
use cjin_runner_cargo::Cargo;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn cargo_metadata_runs_without_the_callers_rustc_wrapper() {
    let bin = tempfile::tempdir().unwrap();
    let wrapper = bin.path().join("failing-wrapper");
    fs::write(&wrapper, "#!/bin/sh\nexit 101\n").unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    for key in ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER"] {
        std::env::set_var(key, &wrapper);
    }
    fixture::fixture("cargo", &["sample/Cargo.toml", "sample/app/Cargo.toml", "sample/app/lib.rs"], |ctx| {
        let top = ctx.evaluator.top().to_path_buf();
        fs::create_dir(top.join("sample/app")).unwrap();
        fs::write(top.join("sample/Cargo.toml"), "[workspace]\nmembers=['app']\n").unwrap();
        fs::write(top.join("sample/app/Cargo.toml"), "[package]\nname='app'\nversion='0.1.0'\n[lib]\npath='lib.rs'\n").unwrap();
        fs::write(top.join("sample/app/lib.rs"), "").unwrap();
        tracer_fake::settle(&top, Some(ctx.state));
        let roots = cjin_runner_cargo::package_roots(&top, &["sample".to_string()]);
        assert_eq!(roots, Ok(vec!["sample/app".to_string()]));
        let cargo = Cargo::new(Execution { ..ctx });
        let meta = cargo.workspace_meta("sample/app");
        assert!(meta.is_ok(), "workspace_meta: {:?}", meta.err());
    });
}
