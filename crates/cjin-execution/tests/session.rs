// codechi:test rit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_rows::{Row, RowSource, GROUP, LIST, OUT, WT};
use cjin_runner::{RunError, TestRun};
use cjin_tracer::Traced;
use std::{collections::BTreeSet, path::Path};
use tracer_fake::Fake;
#[path = "session/programs.rs"]
mod programs;
#[path = "session/homebrew.rs"]
mod homebrew;
#[path = "session/outputs.rs"]
mod outputs;
fn report() -> Traced {
    Traced { code: Some(0), output: "1 passed in 0.01s".into(), ..Default::default() }
}
fn run(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: (BTreeSet<String>, bool),
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<TestRun, RunError> {
    run_with_outside(top, trace, tracked, events, &[], prepare)
}

fn run_with_outside(
    top: &Path,
    trace: Traced,
    tracked: &[&str],
    events: (BTreeSet<String>, bool),
    outside: &[String],
    prepare: impl FnOnce(&Evaluator, &mut Command),
) -> Result<TestRun, RunError> {
    let evaluator = Evaluator::new(top).with_outside(outside);
    let tracer = Fake::new([trace]);
    let ctx = Execution {
        config: &Default::default(),
        tracer: &tracer,
        evaluator: &evaluator,
        state: top,
        tools: None,
        events: Some(&|_| events.clone()),
        tracked: &tracked.iter().map(|s| s.to_string()).collect(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let mut command = Command { program: "python".into(), cases: 1, args: vec![], cwd: top.into(), env: vec![], rows: vec![], graph: None, quiet: None, grace: std::time::Duration::ZERO };
    let begun = begin(&ctx);
    prepare(&evaluator, &mut command);
    execute(&ctx, &case, &begun, command, |_| Ok(()), &|_| {}, &|_inputs_not_known| {}).map_err(|refused| refused.error)
}

fn pending(result: Result<TestRun, RunError>, fault: bool, changed: bool) -> String {
    let RunError::Pending { message, tracer_fault, tree_changed, fault: repeat, retry_on_change, .. } = result.unwrap_err() else { panic!("fatal error") };
    if changed {
        assert_eq!(retry_on_change, None, "{message}");
    }
    assert_eq!(repeat.is_some(), fault || message.contains("(NotInjected)"), "{message}");
    assert_eq!((tracer_fault, tree_changed), (fault, changed), "{message}");
    message
}

#[test]
fn declared_outside_changes_only_count_when_read() {
    let mut failed = Vec::new();
    for (row, declaration, read, change, changed) in [
        ("declared file removed", "file", "file", "remove file", true),
        ("declared file rewritten at same mtime", "file", "file", "rewrite", true),
        ("read folder gains a nested file", "folder", "folder", "add nested", true),
        ("read folder loses an unread file", "folder", "folder", "remove other", true),
        ("unread folder changes", "folder", "none", "add nested", false),
        ("undeclared file removed", "none", "file", "remove file", false),
        ("declared file unchanged", "file", "file", "none", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tmp = tempfile::tempdir().unwrap();
            let top = tmp.path().join("top");
            let outside = tmp.path().join("outside");
            std::fs::create_dir(&top).unwrap();
            std::fs::create_dir(&outside).unwrap();
            let top = top.canonicalize().unwrap();
            let outside = outside.canonicalize().unwrap();
            let file = outside.join("read.bin");
            let folder = outside.join("data");
            let nested = folder.join("nested");
            std::fs::create_dir_all(&nested).unwrap();
            let read_file = folder.join("read.bin");
            let other = nested.join("other.bin");
            for path in [&file, &read_file, &other] {
                std::fs::write(path, "one").unwrap();
                std::fs::File::options().write(true).open(path).unwrap()
                    .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000)).unwrap();
            }
            let file_time = std::fs::metadata(&file).unwrap().modified().unwrap();
            let folder_time = std::fs::metadata(&folder).unwrap().modified().unwrap();
            let nested_time = std::fs::metadata(&nested).unwrap().modified().unwrap();
            let declared = match declaration {
                "file" => vec![file.to_string_lossy().into_owned()],
                "folder" => vec![folder.to_string_lossy().into_owned()],
                _ => vec![],
            };
            let mut trace = report();
            match read {
                "file" => { trace.reads.insert(file.clone()); }
                "folder" => { trace.reads.insert(read_file); }
                _ => {}
            }
            let result = run_with_outside(&top, trace, &[], Default::default(), &declared, |_, _| {
                match change {
                    "remove file" => std::fs::remove_file(&file).unwrap(),
                    "rewrite" => {
                        std::fs::write(&file, "two").unwrap();
                        std::fs::File::options().write(true).open(&file).unwrap().set_modified(file_time).unwrap();
                    }
                    "add nested" => std::fs::write(nested.join("new.bin"), "new").unwrap(),
                    "remove other" => std::fs::remove_file(&other).unwrap(),
                    _ => {}
                }
                std::fs::File::open(&nested).unwrap().set_modified(nested_time).unwrap();
                std::fs::File::open(&folder).unwrap().set_modified(folder_time).unwrap();
            });
            if changed {
                pending(result, false, true);
            } else {
                assert_eq!(result.unwrap().outcome, "pass", "{row}");
            }
        });
        if result.is_err() {
            failed.push(row);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn edit_after_begin_leaves_the_test_pending() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("x");
    std::fs::write(&file, "before").unwrap();
    let result = run(tmp.path(), report(), &[], Default::default(), |eval, command| {
        command.rows.push(eval.now(WT, "x"));
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(file, "after").unwrap();
    });
    assert!(pending(result, false, true).contains("x changed while p:test ran"));
}

#[test]
fn lost_event_or_changed_directory_member_refuses_recording() {
    for (events, why) in
        [((BTreeSet::new(), true), "a file event was lost"), ((["dir/new".into()].into(), false), "dir changed while")]
    {
        let result = run(Path::new("."), report(), &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old")));
        assert!(pending(result, false, true).contains(why));
    }
}

#[test]
fn untracked_open_refuses_recording() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("Cargo.toml"));
    let result = run(&top, trace, &[], Default::default(), |_, _| {});
    assert_eq!(pending(result, false, false),
        "p:test reads Cargo.toml, which git does not track. Track it, or declare it as outside in jin.toml.");
}

/// Ruling 69 (the k10 review): a file the test opened while it ran stays among its reads though it is also among
/// what it is built from (its group).
#[test]
fn a_file_read_while_running_stays_a_read_though_compiled_in() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.extend([top.join("Cargo.toml"), top.join("src/lib.rs")]);
    let result = run(&top, trace, &["Cargo.toml", "src/lib.rs"], Default::default(), |eval, cmd| {
        cmd.graph = Some(("package".into(), vec![eval.now(WT, "Cargo.toml")]));
    }).unwrap();
    let (name, hash, members) = result.group.unwrap();
    assert_eq!(members[0].name, "Cargo.toml");
    assert!(result.rows.contains(&Row::new(GROUP, name, hash)));
    assert!(result.rows.contains(&members[0]), "a read also compiled in left the reads: {:?}", result.rows);
    assert!(result.rows.iter().any(|r| r.kind == WT && r.name == "src/lib.rs"));
}

#[test]
fn only_protected_inert_programs_are_registered_unseen() {
    let programs = [
        "true", "false", "echo", "printf", "sleep", "ps", "kill", "uname", "date", "hostname", "id", "whoami", "vm_stat", "sysctl",
        "sw_vers", "getconf", "launchctl", "cc", "c++", "clang", "clang++", "ld", "ld64", "xcrun", "ar",
    ];
    let mut trace = report();
    trace.unseen = programs.iter().map(|n| format!("/usr/bin/{n} (Protected)")).collect();
    let accepted = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap();
    for name in programs {
        assert!(accepted.rows.iter().any(|r| r.kind == OUT && r.name == format!("/usr/bin/{name}")));
    }
}

#[test]
fn lost_record_names_the_case_and_only_the_fault() {
    let mut trace = report();
    trace.unseen = [
        "/bin/kill (Protected)", "tools/sleep (Protected)", "/usr/bin/vm_stat (Protected)",
        "/bin/ps (Protected)", "bin/sync (ReadLost)",
    ].map(String::from).into();
    let error = pending(run(Path::new("."), trace, &[], Default::default(), |_, _| {}), true, false);
    assert!(error.starts_with("p:test") && error.contains("bin/sync (ReadLost)"), "{error}");
    assert!(!error.contains("Protected") && error.contains("Repeat the same command"), "{error}");
}

#[test]
fn broken_traces_never_return_a_recordable_result() {
    for unseen in ["reader", "/usr/bin/ld (ReadLost)", "true (NotInjected)", "cc"] {
        let mut trace = report();
        trace.unseen.push(unseen.into());
        let error = pending(run(Path::new("."), trace, &[], Default::default(), |_, _| {}), !unseen.ends_with("(NotInjected)"), false);
        assert!(error.contains(unseen), "{error}");
        assert!(!unseen.ends_with("(NotInjected)") || error.contains("killed before the tracer loaded"), "{error}");
    }
}

#[test]
fn startup_failure_stops_even_with_a_local_fault() {
    for unseen in ["test (TracerCannotStart)", "echo (TraceForbidden)"] {
        let mut trace = report();
        trace.unseen = vec!["reader (ReadLost)".into(), unseen.into()];
        let error = run(Path::new("."), trace, &[], Default::default(), |_, _| {}).unwrap_err();
        assert!(matches!(error, RunError::Fatal(e) if e.starts_with("4:") && e.contains(unseen)));
    }
}
