// codechi:test rit
use super::*;
use cjin_rows::{written_name, LIST};
use cjin_runner::{Ending, RunError};
use cjin_tracer::{Process, Traced};
use store_memory::Memory;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DepInfo {
    None,
    Relative,
}

fn host_macro(bytes: &str, traced: bool, dep_info: DepInfo, refusal: Option<&str>) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let target = template(&dir, "a");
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
    match dep_info {
        DepInfo::None => {}
        DepInfo::Relative => {
            fs::write(top.join("a/macro-src"), "source").unwrap();
            fs::write(out.join("expand-0123456789abcdef.d"), format!("{}: macro-src\n", original.display())).unwrap();
        }
    }
    let message = json!({"reason":"compiler-artifact","target":{"kind":["proc-macro"],"name":"expand"},
        "manifest_path":top.join("a/Cargo.toml"),"profile":{"test":false},"package_id":"a",
        "filenames":[published],"fresh":false});
    let mut build = rebuild::recompiled(&fresh);
    build.output.push_str(&format!("\n{message}"));
    build.processes.get_mut(&1).unwrap().paths.insert(original.clone(), WT);
    build.processes.insert(3, Process { image: "cargo".into(), parent: 0, paths: [(original, WT)].into(), ..Default::default() });
    if traced {
        build.processes.insert(4, Process { image: "rustc".into(), parent: 3, paths: [
            (out.join("expand-0123456789abcdef.d"), WT), (top.join("macro-input"), WT),
        ].into(), ..Default::default() });
    }
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        caller_env: vec!["CARGO_PROFILE_TEST_DEBUG".into()],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    let tracer = BuildTracer::new([build, Traced::default()]);
    let mut tracked = std::collections::BTreeSet::from(["macro-input".to_owned()]);
    if dep_info == DepInfo::Relative { tracked.insert("a/macro-src".to_owned()); }
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    tracer_fake::settle(&dir, None);
    let result = runner.run(&case);
    match refusal {
        Some(reason) => assert!(matches!(&result, Err(RunError { ending: Ending::Fatal(e), .. }) if e.contains(reason)), "{result:?}"),
        None => {
            assert!(result.is_ok(), "{result:?}");
            let run = result.unwrap();
            let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
            let input = if dep_info == DepInfo::Relative { "a/macro-src" } else { "macro-input" };
            assert!(built.contains(&evaluator.now(WT, input)), "{built:?}");
            assert!(!run.rows.contains(&evaluator.now(WT, input)), "a compiler input was taken for a read (ruling 69)");
            if !traced {
                let root = evaluator.now(LIST, written_name(""));
                assert_eq!(built.contains(&root), dep_info != DepInfo::Relative, "{built:?}");
                assert!(!run.rows.contains(&root), "{:?}", run.rows);
                let notes = runner.notes();
                assert!(notes.iter().any(|note| note.contains("no compiler trace for") && note.contains("libexpand-0123456789abcdef")), "{notes:?}");
                if dep_info != DepInfo::Relative {
                    assert!(notes.iter().any(|note| note.contains("inputs not known") && note.contains("libexpand-0123456789abcdef")), "{notes:?}");
                }
            }
            assert!(tracer.fake.calls.lock().unwrap()[0].keep.contains(&"CARGO_PROFILE_TEST_DEBUG".to_owned()));
        }
    }
}

#[test]
fn a_consumer_registers_the_host_macros_compiler_reads() {
    host_macro("macro", true, DepInfo::None, None);
}

#[test]
fn a_different_host_image_is_refused() {
    host_macro("stale", true, DepInfo::None, Some("differs"));
}

#[test]
fn a_published_macro_without_a_compiler_trace_or_dep_info_is_widened() {
    host_macro("macro", false, DepInfo::None, None);
}

#[test]
fn a_published_macro_without_a_compiler_trace_takes_its_dep_info() {
    host_macro("macro", false, DepInfo::Relative, None);
}

#[test]
fn a_library_with_missing_dep_info_keeps_the_result_with_widest_cover() {
    use cjin_store::BuildReads;
    artifacts::run_fixture_with_tracer(|runner, case, _, _, tracer| {
        runner.finish_builds();
        let before = tracer.calls.lock().unwrap().len();
        let result = runner.run(case);
        assert!(result.is_ok(), "{result:?}");
        let run = result.unwrap();
        assert_eq!(run.outcome, "pass");
        assert!(run.group.as_ref().unwrap().2.iter().any(|row| row.kind == WT && row.name == "hidden"), "{run:?}");
        let notes = runner.notes();
        assert_eq!(notes.iter().filter(|note| note.contains("libsample") && note.contains("inputs not known")).count(), 1, "{notes:?}");
        assert_eq!(tracer.calls.lock().unwrap().len() - before, 2);
    }, |first, _, store, _, [build, _]| {
        let top = fixture_top();
        fs::write(top.join("hidden"), "unrelated tracked file").unwrap();
        let library = first.join(format!("debug/libsample{}", std::env::consts::DLL_SUFFIX));
        let message = json!({"reason":"compiler-artifact","package_id":"a","profile":{"test":false},
            "manifest_path":top.join("a/Cargo.toml"),
            "target":{"name":"sample","kind":["lib"],"src_path":top.join("a/lib.rs")},
            "filenames":[library]});
        let line = message.to_string();
        let normalized = line.replace(first.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP");
        let key = format!("{}linked-unit:{normalized}", cjin_store::CARGO_EVIDENCE);
        store.save_build_reads(&key, &cjin_rows::blob_id(b"built"), &[cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)]).unwrap();
        let mut rebuilt = build.clone();
        rebuilt.output.push_str(&format!("\n{line}"));
        let run = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(),
            reads: [library].into(), ..Default::default() };
        vec![rebuilt, run]
    });
}

#[test]
fn sdk_aliases_and_linker_process_order_preserve_rows_but_a_header_edit_changes_the_key() {
    use cjin_rows::registration_key;
    artifacts::run_fixture(|runner, case, _, _| {
        let top = fixture_top();
        let build = || {
            command_fixture::settled();
            runner.finish_builds();
            let run = runner.run(case).unwrap();
            let mut rows = run.rows;
            rows.extend(run.group.map(|(_, _, members)| members).unwrap_or_default());
            rows
        };
        let direct = build();
        assert_eq!(direct, build());
        assert!(direct.iter().any(|r| r.kind == WT && r.name == "sdk/include/header.h"));
        assert!(direct.iter().any(|r| r.kind == WT && r.name == "sdk/clang.cfg"));
        assert!(!direct.iter().any(|r| r.kind == OUT), "an undeclared file outside the worktree is no row");
        fs::write(top.join("sdk/include/header.h"), "second").unwrap();
        assert_ne!(registration_key(&direct), registration_key(&build()));
    }, |_, _, _, _, [a, _]| {
        let top = fixture_top();
        let sdk = top.join("sdk");
        fs::create_dir_all(sdk.join("include")).unwrap();
        fs::write(sdk.join("include/header.h"), "first").unwrap();
        fs::write(sdk.join("clang.cfg"), "config").unwrap();
        let alias = top.join("current-sdk");
        std::os::unix::fs::symlink(&sdk, &alias).unwrap();
        std::os::unix::fs::symlink("/usr/bin", sdk.join("bin")).unwrap();
        [(3, &sdk), (9, &alias), (5, &sdk)].into_iter().flat_map(|(pid, root)| {
            let mut build = rebuild::recompiled(a);
            for (child, path) in [(pid, "include/header.h"), (13 - pid, "clang.cfg")] {
                build.processes.insert(child, Process {
                    image: root.join("bin/env"), parent: 1, paths: [(root.join(path), WT)].into(), ..Default::default()
                });
            }
            [build, Traced::default()]
        }).collect()
    });
}
