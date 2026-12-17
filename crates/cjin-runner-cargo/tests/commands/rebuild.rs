// codechi:test rit
//! Scripted Cargo traces distinguish a cached unit from another compilation with identical bytes.
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

pub(super) fn cached(store: &Memory, first: &Traced, second: &Traced, runs: impl FnOnce(&str) -> Vec<Traced>) -> Vec<Traced> {
    let mut key = String::new();
    for line in first.output.lines().chain(second.output.lines()) {
        key = format!("{}unit:{line}", cjin_store::CARGO_EVIDENCE);
        let rows = [cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)];
        store.save_build_reads(&key, &cjin_rows::blob_id(b"built"), &rows).unwrap();
    }
    runs(&key)
}

#[test]
fn a_fresh_unverified_program_requires_a_complete_traced_rebuild() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = top.join("a/target");
    let (commands, fresh) = artifacts::workspace(&top, "a", &output);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"
if [[ "$1" == clean ]]; then
    [[ "$*" == *"--profile test"* && "$*" == *"-p a"* ]]
    exit 0
fi
case "$*" in
{commands}
*) exit 1 ;;
esac"#));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    for lost in [true, false] {
        let store = Memory::default();
        let mut rebuilt = recompiled(&fresh);
        if lost { rebuilt.unseen.push("compiler (ReadLost)".into()); }
        let test = Traced { reads: [output.join("debug/the-program")].into(), ..Default::default() };
        let tracer = tracer_fake::Fake::new([fresh.clone(), rebuilt, test.clone(), test]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None, tools: None,
        };
        let runner = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
        let result = runner.run(&case);
        if lost {
            assert!(matches!(result, Err(cjin_runner::RunError::Fatal(e)) if e.contains("ReadLost")));
            assert!(store.programs(&case.id).unwrap().is_empty());
        } else {
            let Err(cjin_runner::RunError::Learned(keys)) = result else { panic!("{result:?}") };
            assert_eq!(keys, ["a/bin/the-program"]);
            assert!(store.programs(&case.id).unwrap().is_empty());
            store.learn_program(&case.id, &keys[0]).unwrap();
            let run = runner.run(&case).unwrap();
            let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
            assert!(built.contains(&evaluator.now(WT, "the-program")), "what a program the test started was built from is what the test is built from: {run:?}");
            assert!(!run.rows.contains(&evaluator.now(WT, "the-program")), "and never a read: {:?}", run.rows);
        }
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls[0].args, calls[1].args);
        assert_eq!(calls[0].env, calls[1].env);
        assert!(calls[0].keep.contains(&"CARGO_TARGET_DIR".to_owned()));
    }
}

/// The second compilation reads a file outside the package in addition to the units' own sources.
pub(super) fn recompiled(fresh: &Traced) -> Traced {
    let top = std::env::var_os("JIN_COMMANDS_FIXTURE").map(std::path::PathBuf::from).unwrap().join("work");
    Traced {
        code: Some(0),
        output: fresh.output.lines().map(|line| {
            let mut m: serde_json::Value = serde_json::from_str(line).unwrap();
            m["fresh"] = false.into();
            m.to_string()
        }).collect::<Vec<_>>().join("\n"),
        processes: fresh.output.lines().enumerate().map(|(i, line)| {
            let m: serde_json::Value = serde_json::from_str(line).unwrap();
            let image = Path::new(m["executable"].as_str().unwrap());
            let info = image.with_extension("d");
            let name = image.file_name().unwrap();
            (i as u32 + 1, cjin_tracer::Process {
                image: "rustc".into(), paths: [(info, WT), (top.join(name), WT), (top.join("hidden"), WT)].into(), parent: 0,
            })
        }).collect(),
        ..Default::default()
    }
}

#[test]
fn matching_product_registers_its_inputs_and_rechecks_undeclared_reads() {
    artifacts::run_fixture(|runner, case, first, _| {
        let run = runner.run(case).unwrap();
        let built = |run: &cjin_runner::TestRun| run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
        for input in ["b/main.rs", "b/data", "b/Cargo.toml", "hidden"] {
            assert!(built(&run).iter().any(|row| row.name == input), "{input}: {:?}", run.group);
        }
        fs::write(first.parent().unwrap().parent().unwrap().join("hidden"), "changed").unwrap();
        let again = runner.run(case).unwrap();
        assert!(built(&again).iter().any(|r| r.name == "hidden" && r.hash == cjin_rows::blob_id(b"changed")));
    }, |_, dir, store, unit, [a,b]| {
        let hash = cjin_rows::blob_id(b"built");
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        store.save_build_reads(unit, &hash, &[cjin_rows::Row::new(WT, "hidden", cjin_rows::ABSENT)]).unwrap();
        let run = artifacts::report(&dir.join("debug/the-program"));
        vec![run.clone(), a.clone(), recompiled(b), run]
    });
}

#[test]
fn a_worktree_alias_into_target_never_becomes_a_source_row() {
    artifacts::run_fixture(|runner, case, _, _| {
        let run = runner.run(case).unwrap();
        assert!(!run.rows.iter().any(|r| r.name == "alias/tmp/scratch"));
    }, |first, dir, store, unit, _| {
        let top = first.parent().unwrap().parent().unwrap();
        std::os::unix::fs::symlink(dir, top.join("alias")).unwrap();
        let row = Evaluator::new(top).now(WT, "alias/tmp/scratch");
        store.save_build_reads(unit, &cjin_rows::blob_id(b"built"), &[row]).unwrap();
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![artifacts::report(&dir.join("debug/the-program"))]
    });
}

#[test]
fn incremental_session_inherits_verified_rows_and_cleans_unverified_or_stale_sessions() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let target = top.join("a/target");
    let (commands, fresh) = artifacts::workspace(&top, "a", &target);
    fs::write(top.join("hidden"), "v1").unwrap();
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("if [[ \"$1\" == clean ]]; then exit 0; fi\ncase \"$*\" in\n{commands}\n*) exit 1 ;;\nesac"));
    let config = JinConfig {
        runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }],
        ..Default::default()
    };
    let evaluator = Evaluator::new(&top);
    let incr_unit = target.join("debug/incremental/a-unit");
    fs::create_dir_all(incr_unit.join("s-2-new-final")).unwrap();
    let with_incr = |read_old: bool, read_hidden: bool| -> Traced {
        let mut tr = recompiled(&fresh);
        for proc in tr.processes.values_mut() {
            if !read_hidden { proc.paths.remove(&top.join("hidden")); }
            proc.paths.insert(incr_unit.join("s-2-new-working/query-cache.bin"), WT);
            if read_old { proc.paths.insert(incr_unit.join("s-1-old-abc/dep-graph.bin"), WT); }
        }
        tr
    };
    // 1. Clean build saves verified incremental session `s-2-new-final` including `hidden`.
    let store = Memory::default();
    let tracer = tracer_fake::Fake::new([with_incr(false, true)]);
    let tracked = ["hidden".to_owned()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None };
    Cargo::new(ctx, ctx.tracked).with_build_reads(&store).prebuild_cargo(&["a".into()]);
    let unit_line = fresh.output.lines().next().unwrap();
    let unit_key = format!("{}unit:{unit_line}", cjin_store::CARGO_EVIDENCE);
    let saved_incr = store.build_reads(&format!("{}incr:a-unit:{unit_key}", cjin_store::CARGO_EVIDENCE), "s-2-new-final").unwrap();
    assert!(saved_incr.as_ref().is_some_and(|rows| rows.iter().any(|r| r.name == "hidden")));
    // 2. Next build reads verified `s-2-new-final` without re-reading `hidden`: succeeds in 1 call and inherits `hidden`.
    fs::create_dir_all(incr_unit.join("s-3-next-final")).unwrap();
    let mut reuse = with_incr(false, false);
    for proc in reuse.processes.values_mut() {
        proc.paths.remove(&incr_unit.join("s-2-new-working/query-cache.bin"));
        proc.paths.insert(incr_unit.join("s-2-new-final/dep-graph.bin"), WT);
        proc.paths.insert(incr_unit.join("s-3-next-working/query-cache.bin"), WT);
    }
    let tracer2 = tracer_fake::Fake::new([reuse]);
    let ctx2 = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer2, tracked: &tracked, events: None, tools: None };
    Cargo::new(ctx2, ctx2.tracked).with_build_reads(&store).prebuild_cargo(&["a".into()]);
    assert_eq!(tracer2.calls.lock().unwrap().len(), 1);
    let inherited = store.build_reads(&unit_key, &cjin_rows::blob_id(b"built")).unwrap().unwrap();
    assert!(inherited.iter().any(|r| r.name == "hidden"), "inherited rows: {inherited:?}");
    // 3. Reading an unverified prior session `s-1-old-abc` deletes `a-unit` and triggers clean rebuild (2 calls).
    let tracer3 = tracer_fake::Fake::new([with_incr(true, false), with_incr(false, true)]);
    let ctx3 = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer3, tracked: &tracked, events: None, tools: None };
    Cargo::new(ctx3, ctx3.tracked).with_build_reads(&store).prebuild_cargo(&["a".into()]);
    assert_eq!(tracer3.calls.lock().unwrap().len(), 2);
}
