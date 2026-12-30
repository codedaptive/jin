// codechi:test rit
use super::*;
use cjin_runner::{Ending, RunError};
use cjin_store::BuildReads;
use cjin_tracer::Traced;
use store_memory::Memory;

pub(super) use super::command_fixture::cached;

#[test]
fn a_rebuild_with_lost_reads_is_used_and_names_only_tracer_faults() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = template(&dir, "a");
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
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let case = TestCase::parse("r:a/test/suite::one", &config.runners[0]).unwrap();
    let lost = "compiler (ReadLost)";
    let protected = ["/opt/homebrew/bin/dart", "/usr/bin/codesign"];
    let forbidden = ["/opt/homebrew/bin/dart", "/usr/bin/codesign", "/x/tool"];
    use cjin_runner::StopKind;
    for (unseen, compiler_seen, stop, named, protected, append_protected, untraced) in [
        (None, true, None, false, &protected[..], true, false),
        (Some(lost), true, None, true, &protected[..], true, false),
        (Some(lost), false, None, true, &protected[..], true, false),
        (Some(lost), false, None, true, &protected[..0], false, true),
        (Some("/x/tool (TraceForbidden)"), true, None, false, &forbidden[..], true, false),
        (None, false, None, false, &protected[..], true, false),
        (Some(lost), true, Some(StopKind::Ended), true, &protected[..], true, false),
        (Some(lost), true, Some(StopKind::Refused), true, &protected[..], true, false),
    ] {
        let store = Memory::default();
        let mut rebuilt = if let Some(kind) = stop {
            Traced { told: true, refused: kind == StopKind::Refused, code: None, ..Default::default() }
        } else {
            recompiled(&fresh)
        };
        rebuilt.unseen.extend(unseen.map(String::from));
        if !compiler_seen { rebuilt.processes.clear(); }
        if append_protected {
            rebuilt.unseen.extend([
                "/usr/bin/codesign (Protected)".into(),
                "/opt/homebrew/bin/dart (Protected)".into(),
                "/usr/bin/codesign (Protected)".into(),
            ]);
        }
        let test = Traced { reads: [output.join("debug/the-program")].into(), ..Default::default() };
        let tracer = BuildTracer::new([fresh.clone(), rebuilt, test.clone(), test]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None, tools: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        tracer_fake::settle(&dir, None);
        let runner = Cargo::new(ctx).with_build_reads(&store);
        let result = runner.run(&case);
        if let Some(kind) = stop {
            let Err(RunError { ending: Ending::NeverStarted { stop: got, message }, faults, .. }) = result else { panic!("{result:?}") };
            assert!(faults.is_empty());
            assert_eq!(got, kind);
            let expected = match kind {
                StopKind::Ended => "the Cargo build was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.",
                StopKind::Refused => "the Cargo build was not started, because Jin was told to stop; it runs again on the next call.",
                StopKind::Bound | StopKind::PassedOver => unreachable!("no bound row"),
            };
            assert_eq!(message, expected);
            assert_eq!(runner.notes().iter().any(|note| note.contains(lost)), named, "{:?}", runner.notes());
        } else {
            let Err(RunError { ending: Ending::Learned(keys), .. }) = result else { panic!("{unseen:?} {compiler_seen}: {result:?}") };
            assert_eq!(runner.protected(), protected, "{unseen:?} {compiler_seen}");
            assert_eq!(keys, ["a/bin/the-program"]);
            assert_eq!(store.programs(&case.id).unwrap(), ["a/bin/the-program".to_owned()].into());
            let run = runner.run(&case).unwrap();
            let notes = runner.notes();
            assert_eq!(notes.iter().any(|note| note.contains(lost)), named, "{unseen:?} {compiler_seen}: {notes:?}");
            assert_eq!(notes.iter().any(|note| note.contains("no compiler trace for")), untraced, "{notes:?}");
            if untraced {
                assert!(notes.iter().any(|note| note.contains("no compiler trace for") && note.contains("/debug/the-program while building")), "{notes:?}");
            }
            assert!(!notes.iter().any(|note| note.contains("TraceForbidden")), "{notes:?}");
            let built = run.group.as_ref().map(|(_, _, members)| members.clone()).unwrap_or_default();
            assert_eq!(built.contains(&evaluator.now(WT, "the-program")), compiler_seen, "{unseen:?}: {run:?}");
            assert!(!run.rows.contains(&evaluator.now(WT, "the-program")), "and never a read: {:?}", run.rows);
        }
        let calls = tracer.fake.calls.lock().unwrap();
        assert_eq!(calls[0].args, calls[1].args);
        assert_eq!(calls[0].env, calls[1].env);
        assert!(calls[0].keep.contains(&"CARGO_TARGET_DIR".to_owned()));
    }
}

#[test]
fn a_failed_cargo_build_is_a_stop_and_a_build_without_an_exit_code_a_fault() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    let output = template(&dir, "a");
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
    let evaluator = Evaluator::new(&top).set_up().unwrap();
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
        ("traced signal", true, false, Traced { code: None, signal: Some(9), why: "signal 9".into(), output: "error: interrupted".into(), ..Default::default() }, "1:"),
        ("left out without status", true, true, Traced {
            output: format!("error: failed to load manifest for workspace member `{}`", top.join("absent").display()),
            ..Default::default()
        }, "4:"),
        ("no status", true, true, Traced { why: "wait failed".into(), ..Default::default() }, "4:"),
        ("traced deadline", true, false, Traced {
            code: None, over_limit: Some(std::time::Instant::now()), why: "it passed its 360 s deadline".into(), ..Default::default()
        }, "4:"),
        ("traced hang at its deadline", true, false, Traced {
            wall: std::time::Duration::from_secs(360), why: "it stopped answering".into(), ..Default::default()
        }, "4:"),
        ("untraced exit 101", false, false, Traced::default(), "1:"),
        ("listing traced exit 101", true, true, Traced { code: Some(101), output: "error[E0308]: mismatched types".into(), ..Default::default() }, "1:"),
    ] {
        let store = Memory::default();
        let tracer = BuildTracer::new([result]);
        let ctx = Execution {
            config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer,
            tracked: &["hidden".to_owned()].into(), events: None, tools: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        tracer_fake::settle(&dir, None);
        let runner = Cargo::new(ctx);
        let runner = if traced { runner.with_build_reads(&store) } else { runner };
        if listing {
            match runner.list(&config.runners[0], "a") {
                Err(cjin_runner::ListingError::Pending { faults, message, stop: None, unkept: None, .. }) if name == "no status" => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(message, "cargo: cargo build: wait failed");
                    assert_eq!(met.cause, message);
                    assert_eq!(met.fault, cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin"));
                }
                Err(cjin_runner::ListingError::Pending { faults, message, stop: None, unkept: None, .. }) if name == "left out without status" => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    assert_eq!(message, "this folder leaves out a member manifest of the Cargo workspace, so the workspace is left out");
                    assert_eq!(met.cause, message);
                    assert_eq!(met.fault, cjin_cases::ToolFault::new("left-out", "prove in a folder that holds it: absent/Cargo.toml"));
                }
                Err(cjin_runner::ListingError::Fatal(message))
                    if matches!(name, "listing traced exit 101" | "listing traced exit 101 with an untracked read") => {
                    if !message.starts_with(prefix) { failures.push(format!("{name}: expected {prefix:?}, got {message:?}")); }
                }
                Err(other) => panic!("{name}: expected a fatal listing error, got {other:?}"),
                Ok(_) => panic!("{name}: listing succeeded after a failed build"),
            }
        } else {
            match runner.run(&case) {
                Err(RunError { ending: Ending::Fatal(message), faults, .. })
                    if matches!(name, "traced deadline" | "traced hang at its deadline") => {
                    let [met] = faults.as_slice() else { panic!("expected one build fault: {faults:?}") };
                    assert_eq!(message, "the Cargo build was stopped at the 360 s deadline, with every process it started.");
                    assert_eq!(met.cause, message);
                    assert_eq!(met.fault, cjin_cases::ToolFault::new("build-timeout", "[limits] build = \"12m\" in jin.toml"));
                }
                Err(RunError { ending: Ending::Fatal(message), .. }) => {
                    if !message.starts_with(prefix) { failures.push(format!("{name}: expected {prefix:?}, got {message:?}")); }
                    if name == "traced signal" { assert!(message.contains("signal SIGKILL"), "{message}"); }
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
                ..Default::default()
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
        command_fixture::settled();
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
    artifacts::run_fixture(|runner, case, _, target| {
        let alias = fixture_top().join("alias");
        fs::remove_file(&alias).unwrap();
        std::os::unix::fs::symlink(target, alias).unwrap();
        command_fixture::settled();
        let run = runner.run(case).unwrap();
        assert!(!run.rows.iter().any(|r| r.name == "alias/tmp/scratch"));
    }, |_, dir, store, unit, _| {
        let top = fixture_top();
        std::os::unix::fs::symlink(dir, top.join("alias")).unwrap();
        let row = Evaluator::new(&top).set_up().unwrap().now(WT, "alias/tmp/scratch");
        store.save_build_reads(unit, &cjin_rows::blob_id(b"built"), &[row]).unwrap();
        store.learn_program("r:a/test/suite::one", "b/bin/the-program").unwrap();
        vec![artifacts::report(&dir.join("debug/the-program"))]
    });
}
