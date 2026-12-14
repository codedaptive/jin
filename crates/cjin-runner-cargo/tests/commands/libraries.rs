//! Cargo publishes the macro under a short name. Only the compiler's hashed image can own its reads.
use super::*;
use cjin_runner::RunError;
use cjin_tracer::{Process, Traced};
use store_memory::Memory;

fn host_macro(bytes: &str, traced: bool, refusal: Option<&str>) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let target = dir.join("target");
    let (commands, fresh) = artifacts::workspace(&top, "a", &target);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    let ext = std::env::consts::DLL_SUFFIX;
    let published = target.join(format!("debug/libexpand{ext}"));
    let out = target.join("debug/build/a/0123456789abcdef/out");
    let original = out.join(format!("libexpand-0123456789abcdef{ext}"));
    fs::create_dir_all(&out).unwrap();
    fs::write(&published, "macro").unwrap();
    fs::write(&original, bytes).unwrap();
    fs::write(top.join("macro-input"), "read by compiler").unwrap();
    let message = json!({"reason":"compiler-artifact","target":{"kind":["proc-macro"],"name":"expand"},
        "manifest_path":top.join("a/Cargo.toml"),"profile":{"test":false},"package_id":"a",
        "filenames":[published],"fresh":false});
    let mut build = rebuild::recompiled(&fresh);
    build.output.push_str(&format!("\n{message}"));
    build.processes.get_mut(&1).unwrap().paths.insert(original.clone(), WT);
    build.processes.insert(3, Process { image: "cargo".into(), parent: 0, paths: [(original, WT)].into() });
    if traced {
        build.processes.insert(4, Process { image: "rustc".into(), parent: 3, paths: [
            (out.join("expand-0123456789abcdef.d"), WT), (top.join("macro-input"), WT),
        ].into() });
    }
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        caller_env: vec!["CARGO_PROFILE_TEST_DEBUG".into()],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let tracer = tracer_fake::Fake::new([build, Traced::default()]);
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &["macro-input".into()].into(), events: None, tools: None };
    let runner = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let result = runner.run(&case);
    match refusal {
        Some(reason) => assert!(matches!(&result, Err(RunError::Fatal(e)) if e.contains(reason)), "{result:?}"),
        None => {
            assert!(result.unwrap().rows.contains(&evaluator.now(WT, "macro-input")));
            assert!(tracer.calls.lock().unwrap()[0].keep.contains(&"CARGO_PROFILE_TEST_DEBUG".to_owned()));
        }
    }
}

#[test]
fn a_consumer_registers_the_host_macros_compiler_reads() {
    host_macro("macro", true, None);
}

#[test]
fn a_different_host_image_is_refused() {
    host_macro("stale", true, Some("differs"));
}

#[test]
fn a_published_macro_without_a_compiler_trace_is_refused() {
    host_macro("macro", false, Some("no compiler trace"));
}
