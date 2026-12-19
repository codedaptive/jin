// codechi:test rit
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

pub(super) fn cached(store: &Memory, first: &Traced, second: &Traced, runs: impl FnOnce(&str) -> Vec<Traced>) -> Vec<Traced> {
    let mut key = String::new();
    for line in first.output.lines().chain(second.output.lines()) {
        let message: serde_json::Value = serde_json::from_str(line).unwrap();
        let top = Path::new(message["manifest_path"].as_str().unwrap()).ancestors().nth(2).unwrap();
        let target = Path::new(message["executable"].as_str().unwrap()).ancestors().nth(2).unwrap();
        let normalized = line.replace(target.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP");
        key = format!("{}unit:{normalized}", cjin_store::CARGO_EVIDENCE);
        let rows = [cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)];
        store.save_build_reads(&key, &cjin_rows::blob_id(b"built"), &rows).unwrap();
    }
    runs(&key)
}

#[test]
fn a_rebuild_with_lost_reads_is_used_and_names_only_tracer_faults() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = work_folder(&dir, &top, "a");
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
    let lost = "compiler (ReadLost)";
    let faults = vec![(lost.to_string(), vec!["a".to_string()])];
    let protected = ["/opt/homebrew/bin/dart", "/usr/bin/codesign"];
    let forbidden = ["/opt/homebrew/bin/dart", "/usr/bin/codesign", "/x/tool"];
    for (unseen, compiler_seen, expected, protected) in [
        (None, true, vec![], &protected[..]),
        (Some(lost), true, faults.clone(), &protected[..]),
        (Some(lost), false, faults, &protected[..]),
        (Some("/x/tool (TraceForbidden)"), true, vec![], &forbidden[..]),
        (None, false, vec![], &protected[..]),
    ] {
        let store = Memory::default();
        let mut rebuilt = recompiled(&fresh);
        rebuilt.unseen.extend(unseen.map(String::from));
        if !compiler_seen { rebuilt.processes.clear(); }
        rebuilt.unseen.extend([
            "/usr/bin/codesign (cannot prepare traced copy: code signature has entitlements) (Protected)".into(),
            "/opt/homebrew/bin/dart (Protected)".into(),
            "/usr/bin/codesign (the signed copy did not load the tracer) (Protected)".into(),
        ]);
        let test = Traced { reads: [output.join("debug/the-program")].into(), ..Default::default() };
        let tracer = tracer_fake::Fake::new([fresh.clone(), rebuilt, test.clone(), test]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None, tools: None,
        };
        let runner = Cargo::new(ctx, ctx.tracked).with_build_reads(&store);
        let result = runner.run(&case);
        let Err(cjin_runner::RunError::Learned(keys)) = result else { panic!("{unseen:?} {compiler_seen}: {result:?}") };
        assert_eq!(runner.protected(), protected, "{unseen:?} {compiler_seen}");
        assert_eq!(keys, ["a/bin/the-program"]);
        assert!(store.programs(&case.id).unwrap().is_empty());
        store.learn_program(&case.id, &keys[0]).unwrap();
        let run = runner.run(&case).unwrap();
        assert_eq!(runner.tracer_faults(), expected, "{unseen:?} {compiler_seen}");
        let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
        assert_eq!(built.contains(&evaluator.now(WT, "the-program")), compiler_seen, "{unseen:?}: {run:?}");
        assert!(!run.rows.contains(&evaluator.now(WT, "the-program")), "and never a read: {:?}", run.rows);
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls[0].args, calls[1].args);
        assert_eq!(calls[0].env, calls[1].env);
        assert!(calls[0].keep.contains(&"CARGO_TARGET_DIR".to_owned()));
    }
}

pub(super) fn recompiled(fresh: &Traced) -> Traced {
    let top = fixture_top();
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
    artifacts::run_fixture(|runner, case, _, _| {
        let run = runner.run(case).unwrap();
        let built = |run: &cjin_runner::TestRun| run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
        for input in ["b/main.rs", "b/data", "b/Cargo.toml", "hidden"] {
            assert!(built(&run).iter().any(|row| row.name == input), "{input}: {:?}", run.group);
        }
        fs::write(fixture_top().join("hidden"), "changed").unwrap();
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
    }, |_, dir, store, unit, _| {
        let top = fixture_top();
        std::os::unix::fs::symlink(dir, top.join("alias")).unwrap();
        let row = Evaluator::new(&top).now(WT, "alias/tmp/scratch");
        store.save_build_reads(unit, &cjin_rows::blob_id(b"built"), &[row]).unwrap();
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![artifacts::report(&dir.join("debug/the-program"))]
    });
}
