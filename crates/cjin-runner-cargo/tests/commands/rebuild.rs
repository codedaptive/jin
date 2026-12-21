// codechi:test rit
use super::*;
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

pub(super) use super::command_fixture::cached;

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
    let protected = ["/opt/homebrew/bin/dart", "/usr/bin/codesign"];
    for (unseen, compiler_seen, told, named, protected) in [
        (None, true, false, false, &protected[..]),
        (Some(lost), true, false, true, &protected[..]),
        (Some(lost), false, false, true, &protected[..]),
        (Some("/x/tool (TraceForbidden)"), false, false, false, &protected[..]),
        (None, false, false, false, &protected[..]),
        (Some(lost), true, true, false, &protected[..]),
    ] {
        artifacts::workspace(&top, "a", &output);
        let store = Memory::default();
        let mut rebuilt = if told {
            Traced { told: true, code: None, ..Default::default() }
        } else {
            recompiled(&fresh)
        };
        rebuilt.unseen.extend(unseen.map(String::from));
        if !compiler_seen { rebuilt.processes.clear(); }
        rebuilt.unseen.extend([
            "/usr/bin/codesign (Protected)".into(),
            "/opt/homebrew/bin/dart (Protected)".into(),
            "/usr/bin/codesign (Protected)".into(),
        ]);
        let test = Traced { reads: [output.join("debug/the-program")].into(), ..Default::default() };
        let tracer = tracer_fake::Fake::new([fresh.clone(), rebuilt, test.clone(), test]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None,
        };
        let runner = Cargo::new(ctx).with_build_reads(&store);
        let result = runner.run(&case);
        if told {
            let Err(cjin_runner::RunError::Bounded { message, .. }) = result else { panic!("{result:?}") };
            assert!(cjin_runner::ended_by_stop(&message), "{message}");
            assert!(!message.starts_with("4:"), "{message}");
            assert!(runner.notes().is_empty(), "{:?}", runner.notes());
        } else {
            let Err(cjin_runner::RunError::Learned(keys)) = result else { panic!("{unseen:?} {compiler_seen}: {result:?}") };
            assert_eq!(runner.protected(), protected, "{unseen:?} {compiler_seen}");
            assert_eq!(keys, ["a/bin/the-program"]);
            assert!(store.programs(&case.id).unwrap().is_empty());
            store.learn_program(&case.id, &keys[0]).unwrap();
            let run = runner.run(&case).unwrap();
            let notes = runner.notes();
            assert_eq!(notes.iter().any(|note| note.contains(lost)), named, "{unseen:?} {compiler_seen}: {notes:?}");
            if unseen == Some("/x/tool (TraceForbidden)") {
                assert!(notes.iter().any(|note| note == "r: tracer could not start: ptrace was refused; built untraced: a, tests whose build nothing tells cover every tracked file"), "{notes:?}");
                assert!(!notes.iter().any(|note| note.contains("could not see")), "{notes:?}");
            }
            let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
            assert_eq!(built.contains(&evaluator.now(WT, "the-program")), compiler_seen, "{unseen:?}: {run:?}");
            assert!(!run.rows.contains(&evaluator.now(WT, "the-program")), "and never a read: {:?}", run.rows);
        }
        let calls = tracer.calls.lock().unwrap();
        assert_eq!(calls[0].args, calls[1].args);
        assert_eq!(calls[0].env, calls[1].env);
        assert!(calls[0].keep.contains(&"CARGO_TARGET_DIR".to_owned()));
    }
}

#[test]
fn a_failed_cargo_build_is_a_stop_and_a_build_without_an_exit_code_a_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = work_folder(&dir, &top, "a");
    let (commands, _) = artifacts::workspace(&top, "a", &output);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!(r#"
case "$1 $2" in
  "build --profile") echo 'error[E0308]: mismatched types' >&2; exit 101 ;;
esac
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
    let mut failures = Vec::new();
    let untracked = top.join("untracked-input");
    fs::write(&untracked, "read by the failed build").unwrap();
    let read_untracked = || Traced {
        code: Some(101), output: "error[E0308]: mismatched types".into(), reads: [untracked.clone()].into(),
        kinds: [(untracked.clone(), WT)].into(), ..Default::default()
    };
    for (name, traced, listing, result, prefix) in [
        ("traced exit 101", true, false, Traced { code: Some(101), output: "error[E0308]: mismatched types".into(), ..Default::default() }, "1:"),
        ("traced exit 101 with an untracked read", true, false, read_untracked(), "1:"),
        ("listing traced exit 101 with an untracked read", true, true, read_untracked(), "1:"),
        ("traced deadline", true, false, Traced { code: None, over_limit: true, why: "it passed its 360 s deadline".into(), ..Default::default() }, "4:"),
        ("untraced exit 101", false, false, Traced::default(), "1:"),
        ("listing traced exit 101", true, true, Traced { code: Some(101), output: "error[E0308]: mismatched types".into(), ..Default::default() }, "1:"),
    ] {
        let store = Memory::default();
        let tracer = tracer_fake::Fake::new([result]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None,
        };
        let runner = Cargo::new(ctx);
        let runner = if traced { runner.with_build_reads(&store) } else { runner };
        if listing {
            match runner.list(&crate::listing_call(&config.runners[0], "a")) {
                Err(cjin_runner::ListingError::Fatal(message)) => {
                    if !message.starts_with(prefix) { failures.push(format!("{name}: expected {prefix:?}, got {message:?}")); }
                }
                Err(other) => panic!("{name}: expected a fatal listing error, got {other:?}"),
                Ok(_) => panic!("{name}: listing succeeded after a failed build"),
            }
        } else {
            match runner.run(&case) {
                Err(cjin_runner::RunError::Fatal(message)) => {
                    if !message.starts_with(prefix) { failures.push(format!("{name}: expected {prefix:?}, got {message:?}")); }
                }
                other => panic!("{name}: expected a fatal build error, got {other:?}"),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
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
        super::command_fixture::record(&dir.join("debug/the-program"), unit, &hash, &[cjin_rows::Row::new(WT, "hidden", cjin_rows::ABSENT)]);
        let run = artifacts::report(&dir.join("debug/the-program"));
        vec![run.clone(), a.clone(), recompiled(b), run]
    });
}

#[test]
fn damaged_unit_record_forces_a_traced_rebuild_despite_matching_store_rows() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = work_folder(&dir, &top, "a");
    let (commands, fresh) = artifacts::workspace(&top, "a", &output);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("if [[ $1 == clean ]]; then exit 0; fi\ncase \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    let store = Memory::default();
    cached(&store, &fresh, &fresh, |_| vec![]);
    for line in fresh.output.lines() {
        let key = format!("{}linked-unit:{}", cjin_store::CARGO_EVIDENCE,
            line.replace(output.to_str().unwrap(), "$TARGET").replace(top.to_str().unwrap(), "$TOP"));
        store.save_build_reads(&key, &cjin_rows::blob_id(b"built"), &[cjin_rows::Row::new(WT, "missing", cjin_rows::ABSENT)]).unwrap();
    }
    fs::write(output.join("debug/the-program.cjin-unit"), "broken").unwrap();
    let test = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(), ..Default::default() };
    let tracer = tracer_fake::Fake::new([fresh.clone(), recompiled(&fresh), test]);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &Default::default(), events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let result = runner.run(&case);
    let calls = tracer.calls.lock().unwrap();
    assert!(calls.len() >= 3 && calls[1].args.iter().any(|arg| arg == "build"), "{calls:?}");
    assert_eq!(result.unwrap().outcome, "pass");
}

#[test]
fn untraced_build_records_dep_info_inputs() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = work_folder(&dir, &top, "a");
    let (commands, fresh) = artifacts::workspace(&top, "a", &output);
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("if [[ $1 == clean ]]; then exit 0; fi\ncase \"$*\" in\n{commands}\n*) exit 1 ;; esac"));
    fs::write(output.join("debug/the-program.d"), format!("the-program: {}\n", top.join("a/main.rs").display())).unwrap();
    let mut rebuilt = recompiled(&fresh);
    rebuilt.processes.clear();
    rebuilt.unseen.push("/x/tool (TraceForbidden)".into());
    let tracer = tracer_fake::Fake::new([fresh, rebuilt, Traced::default()]);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let store = Memory::default();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &["a/main.rs".to_owned()].into(), events: None };
    let runner = Cargo::new(ctx).with_build_reads(&store);
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let _ = runner.run(&case);
    let record = fs::read(output.join("debug/the-program.cjin-unit"));
    assert!(record.is_ok(), "{record:?}");
    let record: serde_json::Value = serde_json::from_slice(&record.unwrap()).unwrap();
    assert_eq!(record["trace"], "untraced");
    assert!(record["rows"].as_array().unwrap().iter().any(|row| row[0] == WT && row[1] == "a/main.rs"), "{record}");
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
        super::command_fixture::record(&dir.join("debug/the-program"), unit, &cjin_rows::blob_id(b"built"), &[row]);
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![artifacts::report(&dir.join("debug/the-program"))]
    });
}
