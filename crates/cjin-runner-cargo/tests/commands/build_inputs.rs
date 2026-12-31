// codechi:test rit
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::{Process, Traced};
use store_memory::Memory;

fn script_run(read: &str, expected: Option<&str>) {
    script_run_storing(read, expected, &[], &[]);
}

fn script_run_storing(read: &str, expected: Option<&str>, stored: &[cjin_rows::Row], tracked: &[&str]) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let work = dir.join("work-targets");
    fs::create_dir(&work).unwrap();
    std::os::unix::fs::symlink(&work, dir.join("cargo-work")).unwrap();
    let target = dir.join("real");
    fs::create_dir_all(&target).unwrap();
    let alias = template(&dir, "a");
    std::os::unix::fs::symlink(&target, &alias).unwrap();
    let (commands, fresh) = artifacts::workspace(&top, "a", &alias);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    let image = alias.join("debug/build/a/hash/out/build_script_build");
    fs::create_dir_all(image.parent().unwrap()).unwrap();
    fs::write(&image, "script").unwrap();
    let on_disk = target.join(read);
    if !on_disk.exists() {
        fs::create_dir_all(on_disk.parent().unwrap()).unwrap();
        fs::write(&on_disk, "stale").unwrap();
    }
    let message = json!({"reason":"compiler-artifact","target":{"kind":["custom-build"]},
        "manifest_path":top.join("a/Cargo.toml"),"package_id":"a","filenames":[image],"fresh":false});
    let out = json!({"reason":"build-script-executed","package_id":"a","out_dir":alias.join("debug/build/a/gen/out")});
    let foreign = json!({"reason":"build-script-executed","package_id":"b","out_dir":alias.join("debug/build/b/abc/out")});
    let mut build = fresh.clone();
    build.output.push_str(&format!("\n{message}\n{out}\n{foreign}"));
    let real = plain_path::canonical(&image, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    build.processes.insert(1, Process {
        image: "rustc".into(), paths: [(real.with_extension("d"), WT)].into(), parent: 0, ..Default::default()
    });
    build.processes.insert(2, Process {
        image: real, paths: [(top.join("script-input"), WT), (target.join(read), WT)].into(), parent: 0,
        ..Default::default()
    });
    if read == "debug/the-program" {
        build.processes.insert(3, Process { image: target.join(read), parent: 2, ..Default::default() });
    }
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    rebuild::cached(&store, &fresh, &fresh, |unit| {
        let mut rows = vec![evaluator.now(WT, "program-input")];
        rows.extend(stored.iter().cloned());
        store.save_build_reads(unit, &cjin_rows::blob_id(b"built"), &rows).unwrap();
        vec![]
    });
    let rebuild = !stored.is_empty() && tracked.is_empty();
    let mut replies = vec![build];
    if rebuild {
        let mut rebuilt = rebuild::recompiled(&fresh);
        rebuilt.processes.get_mut(&2).unwrap().paths.insert(top.join("a/main.rs"), WT);
        replies.push(rebuilt);
    }
    replies.push(Traced::default());
    let tracer = BuildTracer::new(replies);
    let tracked = tracked.iter().map(|name| (*name).to_owned()).collect();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    tracer_fake::settle(&dir, None);
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let result = runner.run(&TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap());
    if rebuild {
        let run = result.unwrap_or_else(|error| panic!("{error:?}"));
        let calls = tracer.fake.calls.lock().unwrap();
        assert_eq!(calls.iter().filter(|call| call.program.as_os_str() == top.join("cargo").as_os_str()
            && call.args.first().is_some_and(|arg| arg == "build")).count(), 2, "{calls:?}");
        let members = run.group.iter().flat_map(|(_, _, members)| members.iter());
        assert!(!run.rows.iter().chain(members).any(|row| row == &stored[0]), "{run:?}");
        return;
    }
    match expected {
        Some(input) => {
            assert!(result.is_ok(), "{result:?}");
            let run = result.unwrap();
            let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
            assert!(built.contains(&evaluator.now(WT, input)), "a compiler input is not among what the test is built from: {built:?}");
            assert!(!run.rows.contains(&evaluator.now(WT, input)), "a compiler input was taken for a read (ruling 69)");
        }
        None => {
            assert!(result.is_ok(), "{result:?}");
            let gaps: Vec<_> = runner.notes().into_iter().filter(|n| n.contains("did not attribute")).collect();
            assert!(matches!(gaps.as_slice(), [line] if line.contains(read)), "{gaps:?}");
        }
    }
}

#[test]
fn build_script_launching_a_workspace_program_inherits_its_build_reads() {
    script_run("debug/the-program", Some("program-input"));
}

#[test]
fn a_settled_row_never_makes_stored_build_reads_stale() {
    let lock = cjin_rows::Row::new(WT, "Cargo.lock", "an older lock");
    let toolchain = cjin_rows::Row::new(cjin_rows::DECL, "version:rustc -vV", "an older compiler");
    script_run_storing("debug/the-program", Some("program-input"), &[lock, toolchain], &["Cargo.lock"]);
}

#[test]
fn an_untracked_missing_lock_makes_stored_build_reads_stale() {
    let lock = cjin_rows::Row::new(WT, "Cargo.lock", "an older lock");
    let toolchain = cjin_rows::Row::new(cjin_rows::DECL, "version:rustc -vV", "an older compiler");
    script_run_storing("debug/the-program", Some("program-input"), &[lock, toolchain], &[]);
}

#[test]
fn real_script_image_matches_symlinked_target_and_its_own_out_dir() {
    script_run("debug/build/a/gen/out/data", Some("script-input"));
}

#[test]
fn an_out_dir_of_a_package_cargo_metadata_does_not_list_is_named_and_the_build_stands() {
    script_run("debug/build/b/abc/out/the-program", None);
}

#[test]
fn unreported_program_used_by_a_script_is_named_and_the_build_stands() {
    script_run("release/the-program", None);
}

#[test]
fn finishing_the_builds_keeps_the_run_folder_and_cached_metadata() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = template(&dir, "a");
    let (commands, fresh) = artifacts::workspace(&top, "a", &output);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("case \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let store = Memory::default();
    rebuild::cached(&store, &fresh, &fresh, |_| vec![]);
    let tracer = BuildTracer::new([fresh.clone(), Traced::default(), fresh, Traced::default()]);
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
        tracked: &Default::default(), events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let start = || Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let first = start();
    tracer_fake::settle(&dir, None);
    first.prebuild_cargo(&["a".into()]);
    let meta = first.workspace_meta("a").unwrap();
    first.run(&case).unwrap();
    first.finish_builds();
    assert!(std::sync::Arc::ptr_eq(&meta, &first.workspace_meta("a").unwrap()));
    let target = Path::new(meta["target_directory"].as_str().unwrap());
    assert!(target.is_dir());
    let second = start();
    second.run(&case).unwrap();
    assert_ne!(second.workspace_meta("a").unwrap()["target_directory"], meta["target_directory"]);
}

#[test]
fn a_stale_data_file_in_deps_is_named_and_not_an_input_of_this_unit() {
    script_run("debug/deps/stale.data", None);
}

#[test]
fn only_harnesses_with_a_cargo_executable_dependency_request_exclusive_recording() {
    artifacts::run_fixture(|runner, case, first, _| {
        let selected = [(case.clone(), vec![])];
        let info = first.join("debug/suite-a.d");
        for (variable, nested) in [("CARGO_MANIFEST_DIR", false), ("CARGO", true)] {
            fs::write(&info, format!("suite: check.rs\n# env-dep:{variable}=/tools/cargo\n")).unwrap();
            let alone = runner.prebuild_selected(&selected, 4).unwrap();
            assert_eq!(alone.contains(&case.id), nested);
        }
    }, |_, _, _, _, _| vec![]);
}
