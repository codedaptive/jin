use cjin_cases::{JinConfig, RunnerConfig, TestCase};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::WT;
use cjin_runner_cargo::Cargo;
use cjin_tracer::Traced;
use serde_json::json;
use std::time::{Duration, Instant};
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path};
use store_memory::Memory;

pub(super) fn script(path: &Path, body: &str) {
    let shell = if cfg!(target_os = "macos") { "/opt/homebrew/bin/bash" } else { "/bin/bash" };
    fs::write(path, format!("#!{shell}\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

pub(super) fn work_folder(state: &Path, top: &Path, workspace: &str) -> std::path::PathBuf {
    fs::create_dir_all(top).unwrap();
    let key = format!("{}\n{workspace}", top.canonicalize().unwrap().display());
    let parent = state.join("cargo-work");
    fs::create_dir_all(&parent).unwrap();
    parent.join(&cjin_rows::blob_id(key.as_bytes())[..16])
}

pub(super) fn fixture_top() -> std::path::PathBuf {
    std::path::PathBuf::from(env::var_os("JIN_COMMANDS_FIXTURE").unwrap()).join("work")
}

pub(super) fn fixture() -> Option<std::path::PathBuf> {
    let Some(dir) = env::var_os("JIN_COMMANDS_FIXTURE") else {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let top = dir.join("work");
        let output = std::process::Command::new(env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("JIN_COMMANDS_FIXTURE", dir)
            .env("CARGO", top.join("cargo"))
            .env("PATH", top)
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{output:?}");
        return None;
    };
    Some(dir.into())
}

pub(super) fn record(image: &Path, unit: &str, artifact: &str, rows: &[cjin_rows::Row]) {
    let mut path = image.canonicalize().unwrap().into_os_string();
    path.push(".cjin-unit");
    let rows: Vec<_> = rows.iter().map(|row| json!([row.kind, row.name, row.hash])).collect();
    fs::write(path, json!({"unit":unit,"artifact":artifact,"trace":"traced","rows":rows,"readers":{}}).to_string()).unwrap();
}

pub(super) fn cached(_store: &Memory, first: &Traced, second: &Traced, runs: impl FnOnce(&str) -> Vec<Traced>) -> Vec<Traced> {
    let mut key = String::new();
    for line in first.output.lines().chain(second.output.lines()) {
        let message: serde_json::Value = serde_json::from_str(line).unwrap();
        let top = Path::new(message["manifest_path"].as_str().unwrap()).ancestors().nth(2).unwrap();
        let target = Path::new(message["executable"].as_str().unwrap()).ancestors().nth(2).unwrap();
        let normalized = line.replace(target.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP");
        key = format!("{}linked-unit:{normalized}", cjin_store::CARGO_EVIDENCE);
        let rows = [cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)];
        record(Path::new(message["executable"].as_str().unwrap()), &key, &cjin_rows::blob_id(b"built"), &rows);
    }
    runs(&key)
}

pub(super) fn report(path: &Path) -> Traced {
    Traced { reads: [path.into()].into(), ..Default::default() }
}

pub(super) fn workspace(top: &Path, name: &str, target: &Path) -> (String, Traced) {
    let root = top.join(name);
    let manifest = root.join("Cargo.toml");
    let debug = target.join("debug");
    let suite = debug.join(format!("suite-{name}"));
    let bin = debug.join("the-program");
    let program = json!({"name":"the-program","kind":["bin"],"src_path":root.join("main.rs")});
    let demo = json!({"name":"demo","kind":["example"],"src_path":root.join("examples/demo.rs")});
    let harness = json!({"name":"suite","kind":["test"]});
    fs::create_dir_all(root.join("examples")).unwrap();
    fs::write(&manifest, "[workspace]\n").unwrap();
    fs::write(root.join("main.rs"), "source").unwrap();
    fs::write(root.join("examples/demo.rs"), "example").unwrap();
    for file in [&suite, &bin, &debug.join("examples/demo"), &debug.join("build/b/abc/out/the-program"),
        &debug.join("deps/stale.data"), &target.join("release/the-program"), &target.join("tmp/scratch")] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "built").unwrap();
    }
    fs::write(suite.with_extension("d"), "suite: check.rs").unwrap();
    fs::write(bin.with_extension("d"), "the-program: main.rs data").unwrap();
    let meta = json!({"target_directory":target,"packages":[
        {"id":name,"name":name,"manifest_path":manifest,"targets":[harness,program,demo]}],
        "resolve":{"nodes":[{"id":name,"deps":[]}]}});
    let test = json!({"reason":"compiler-artifact","package_id":name,"profile":{"test":true},
        "manifest_path":manifest,"target":harness,"executable":suite});
    let artifact = json!({"reason":"compiler-artifact","package_id":name,"profile":{"test":false},
        "manifest_path":manifest,"target":program,"executable":bin,"filenames":[bin]});
    let output = format!("{test}\n{artifact}");
    let report = Traced { code: Some(0), output, ..Default::default() };
    (format!(r#"*"/{name}/Cargo.toml"*) echo '{meta}' ;;"#), report)
}

pub(super) fn lay_out(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf, Traced, Traced) {
    let top = dir.join("work");
    let first = work_folder(dir, &top, "a");
    let outside = dir.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let alias = work_folder(dir, &top, "b");
    if alias.symlink_metadata().is_err() {
        std::os::unix::fs::symlink(&outside, &alias).unwrap();
    }
    let (a, first_build) = workspace(&top, "a", &first);
    let (b, second_build) = workspace(&top, "b", &alias);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{a}\n{b}\n*) exit 1 ;; esac"));
    (first, outside, first_build, second_build)
}

pub(super) fn run_fixture(check: impl FnOnce(&mut Cargo, &TestCase, &Path, &Path), reports: impl FnOnce(&Path, &Path, &Memory, &str, [&Traced; 2]) -> Vec<Traced>) {
    run_fixture_with_tracer(|runner, case, first, outside, _| check(runner, case, first, outside), reports);
}

pub(super) fn run_fixture_with_tracer(check: impl FnOnce(&mut Cargo, &TestCase, &Path, &Path, &tracer_fake::Fake), reports: impl FnOnce(&Path, &Path, &Memory, &str, [&Traced; 2]) -> Vec<Traced>) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let (first, outside, first_build, second_build) = lay_out(&dir);
    let roots = vec!["a".into(), "b".into()];
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots, program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let runs = cached(&store, &first_build, &second_build, |unit| reports(&first, &outside, &store, unit, [&first_build, &second_build]));
    let tracer = tracer_fake::Fake::new([first_build, second_build].into_iter().chain(runs));
    let ctx = Execution {
        config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &["hidden", "sdk/include/header.h", "sdk/clang.cfg"].map(String::from).into(),
        events: None,
    };
    let mut runner = Cargo::new(ctx).with_build_reads(&store);
    let config = &config.runners[0];
    runner.prebuild_cargo(&config.roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>(), Instant::now() + Duration::from_secs(3600));
    check(&mut runner, &TestCase::parse("r:a/test/suite::one", config).unwrap(), &first, &outside, &tracer);
}
