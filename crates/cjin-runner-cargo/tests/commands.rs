#![cfg(unix)]
//! Exercise the adapter through the same process interface Cargo and rustc provide.
use cjin_cases::{JinConfig, RunnerConfig};
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_rows::{RowSource, OUT, WT};
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use serde_json::json;
use std::{env, fs, os::unix::fs::PermissionsExt, path::Path};

fn script(path: &Path, body: &str) {
    let shell = if cfg!(target_os = "macos") { "/opt/homebrew/bin/bash" } else { "/bin/bash" };
    fs::write(path, format!("#!{shell}\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn builds_all_configured_roots_and_parses_compiler_and_libtest_output() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let top = dir.join("work");
    fs::create_dir_all(top.join("a/src")).unwrap();
    fs::create_dir_all(top.join("b")).unwrap();
    fs::write(top.join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(top.join("a/src/lib.rs"), "library").unwrap();
    let outside = dir.join("local source.rs");
    fs::write(&outside, "outside").unwrap();
    let binary = top.join("suite");
    let manifest = top.join("a/Cargo.toml");
    let target = json!({"name":"sample","kind":["lib"]});
    let metadata = json!({"packages":[
        {"id":"a","name":"alpha","manifest_path":manifest,"targets":[target]},
        {"id":"b","name":"beta","manifest_path":top.join("b/Cargo.toml"),"targets":[]}
    ],"resolve":{"nodes":[{"id":"a","deps":[]}]}});
    let artifact = json!({"reason":"compiler-artifact","profile":{"test":true},
        "manifest_path":manifest,"target":target,"executable":binary});
    script(
        &top.join("rustc"),
        r#"[[ "$*" == '-vV' ]]
echo 'host: test-target'"#,
    );
    script(
        &top.join("cargo"),
        &format!(
            r#"
echo "$*" >> calls
case "$1 $2" in
  "metadata --format-version") echo '{metadata}' ;;
  "test --no-run") echo '{artifact}' ;;
  "test --doc") echo '  Doc-tests sample' >&2; echo 'src/lib.rs - one (line 1): test' ;;
  *) exit 1 ;;
esac"#
        ),
    );
    script(
        &binary,
        r#"case "$*" in
  "--list --format terse") printf 'one: test\nskipped: test\nother: benchmark\n' ;;
  "--list --ignored --format terse") echo 'skipped: test' ;;
  *) exit 1 ;;
esac"#,
    );
    fs::write(binary.with_extension("d"), "suite.d: ignore\nsuite: a/src/lib.rs ../local\\ source.rs ../missing\n").unwrap();
    env::set_var("CARGO", top.join("cargo"));
    env::set_var("PATH", &top);
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let ctx = Execution {
        config: &config,
        evaluator: &evaluator,
        state: &dir,
        tracer: &tracer_fake::Fake::new([]),
        tracked: &Default::default(),
        events: None,
        tools: None,
    };
    let runner = Cargo::new(ctx, ctx.tracked);
    runner.prebuild_cargo(&["a".into()]);
    let found = runner.list(&config.runners[0], "a").unwrap();
    assert_eq!(found.tests, ["r:a/unit/sample::one", "r:a/doc/lib::src/lib.rs - one (line 1)"]);
    assert_eq!(found.ignored, ["r:a/unit/sample::skipped"]);
    assert!(found.rows.contains(&evaluator.now(WT, "a/src/lib.rs")));
    let external: Vec<_> = found.rows.iter().filter(|r| r.kind == OUT).cloned().collect();
    assert_eq!(external, [evaluator.now(OUT, outside.to_str().unwrap())]);
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    let path = top.join("Cargo.toml");
    let path = path.display();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            format!("metadata --format-version 1 --filter-platform test-target --manifest-path {path}"),
            format!("test --no-run --keep-going --message-format=json --manifest-path {path} -p alpha -p beta"),
            format!("test --doc --no-fail-fast --manifest-path {path} -p alpha -p beta -- --list --format terse"),
        ]
    );
}
