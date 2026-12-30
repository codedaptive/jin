// codechi:test zut
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{ReadRows, Row, RowSource};
use cjin_tracer::Traced;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

struct Repo;

impl RowSource for Repo {
    fn top(&self) -> &Path { Path::new("/repo") }
    fn now(&self, _: &str, _: &str) -> Row { unreachable!() }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn trace_build_reports_no_temp_folder_instead_of_a_tracer_fault() {
    let met = std::time::Instant::now();
    let tracer = tracer_fake::Fake::new([Traced {
        no_temp_folder: Some(cjin_tracer::NoTempFolder {
            folder: "/tmp/x".into(), kind: std::io::ErrorKind::NotADirectory,
            message: "Not a directory (os error 20)".into(), met,
        }),
        unseen: vec!["cargo (TracerCannotStart: x)".into()],
        ..Default::default()
    }]);
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Repo,
        state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    *runner.host.lock().unwrap() = Some("aarch64-apple-darwin".into());
    let result = runner.trace_build(Path::new("/repo"), (&["r".into()], true), &[], "build-timeout", |_, _| None);
    assert_eq!(result.err(), Some(cjin_runner::StepFault::Tool(cjin_runner::MetFault {
        fault: cjin_cases::ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"),
        cause: "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)".into(),
        met,
    })));
    assert!(runner.notes().is_empty());
}

#[test]
fn trace_build_names_the_tracer_fault_whatever_the_build_returns() {
    let mut failures = Vec::new();
    for (label, code, over_limit, told, refused, success) in [
        ("over_limit", None, true, false, false, false),
        ("told", None, false, true, false, false),
        ("refused", None, false, false, true, false),
        ("failed build", Some(101), false, false, false, false),
        ("success", Some(0), false, false, false, true),
    ] {
        let tracer = tracer_fake::Fake::new([Traced {
            code, over_limit, told, refused,
            output: "build output\n".into(),
            unseen: vec!["child (ReadLost)".into(), "cargo (TracerCannotStart: could not make the scratch TMPDIR: x)".into()],
            ..Default::default()
        }]);
        let ctx = Execution {
            config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Repo,
            state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let runner = Cargo::new(ctx);
        *runner.host.lock().unwrap() = Some("aarch64-apple-darwin".into());
        let result = runner.trace_build(Path::new("/repo"), (&["r".into()], true), &[], "build-timeout", |_, _| None);
        if result.is_ok() != success {
            failures.push(format!("{label}: expected success={success}, got success={}", result.is_ok()));
        }
        let notes = runner.notes();
        if notes != ["the tracer could not see child (ReadLost), cargo (TracerCannotStart: could not make the scratch TMPDIR: x) while building /repo."] {
            failures.push(format!("{label}: notes {notes:?}"));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

fn trace_build_case(code: Option<i32>, signal: Option<i32>, classify_tool: bool, for_listing: bool, unseen: &[&str], kept: bool, explained: Option<bool>) {
    use cjin_runner::{MetFault, RunFault, StepFault};
    let reads: BTreeSet<PathBuf> = ["/repo/src/lib.rs".into()].into();
    let kinds: BTreeMap<PathBuf, &'static str> = [("/repo/src/lib.rs".into(), "wt")].into();
    let created: BTreeSet<PathBuf> = ["/repo/target/output".into()].into();
    let unresolved = reads.clone();
    let tracer = tracer_fake::Fake::new([Traced {
        code, signal, reads: reads.clone(), kinds: kinds.clone(), created: created.clone(), unresolved: unresolved.clone(),
        removed: ["/repo/removed".into()].into(), renamed: [("/repo/to".into(), "/repo/from".into())].into(),
        unresolved_rename_from: ["/repo/from".into()].into(),
        why: "build exit".into(), output: "compile error".into(),
        unseen: unseen.iter().map(|entry| (*entry).into()).collect(), ..Default::default()
    }]);
    let config = JinConfig::default();
    let tracked = BTreeSet::new();
    let ctx = Execution {
        config: &config, tracked: &tracked, evaluator: &Repo,
        state: Path::new("/repo/state"), tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let runner = Cargo::new(ctx);
    *runner.host.lock().unwrap() = Some("aarch64-apple-darwin".into());
    let before = SystemTime::now();
    let result = runner.trace_build(Path::new("/repo"), (&["r".into(), "s".into()], for_listing), &[], "listing-timeout", |_, seen| {
        classify_tool.then(|| StepFault::Tool(MetFault {
            met: seen, fault: cjin_cases::ToolFault::internal(), cause: "classified".into(),
        }))
    });
    let after = SystemTime::now();
    if let Some(explained) = explained {
        assert_eq!(result.as_ref().ok().map(|(_, e)| *e), Some(explained));
    }
    let stash = runner.failed_reads.lock().unwrap();
    if code == Some(101) && !classify_tool {
        assert_eq!(result.as_ref().err(), Some(&StepFault::Run(RunFault::Failed(
            "1:Cargo build failed build exit: compile error".into(),
        ))));
    }
    if kept {
        let fault = result.err().unwrap();
        assert!(matches!(&fault, StepFault::Run(RunFault::Failed(message)) if message.starts_with("1:")));
        assert_eq!(stash.len(), 2);
        for root in ["r", "s"] {
            let saved = stash.get(root).unwrap();
            assert_eq!(saved.fault, fault);
            assert_eq!(saved.reads, reads);
            assert_eq!(saved.kinds, kinds);
            assert_eq!(saved.evidence, cjin_rows::RunEvidence {
                created: created.clone(), removed: ["/repo/removed".into()].into(),
                renamed: [("/repo/to".into(), "/repo/from".into())].into(),
                unresolved: ["/repo/from".into()].into(),
            });
            assert_eq!(saved.unresolved, unresolved);
            assert!((before..=after).contains(&saved.started));
        }
    } else {
        assert!(stash.is_empty());
        if code == Some(0) {
            assert!(result.is_ok());
        } else if classify_tool || (code.is_none() && signal.is_none()) {
            assert!(matches!(result, Err(StepFault::Tool(_))));
        } else {
            assert!(matches!(result, Err(StepFault::Run(RunFault::Failed(_)))));
        }
    }
}

macro_rules! trace_build_rows {
    ($($name:ident => ($code:expr, $signal:expr, $classify:expr, $for_listing:expr, $unseen:expr, $kept:expr, $explained:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { trace_build_case($code, $signal, $classify, $for_listing, $unseen, $kept, $explained); }
    )+};
}
trace_build_rows! {
    failed_exit_keeps_each_root => (Some(101), None, false, true, &[], true, None),
    failed_listing_with_lost_read_is_not_kept => (Some(101), None, false, true, &["child (ReadLost)"], false, None),
    failed_prove_exit_is_not_kept => (Some(101), None, false, false, &[], false, None),
    signal_without_exit_is_not_kept => (None, Some(9), false, true, &[], false, None),
    no_exit_or_signal_is_not_kept => (None, None, false, true, &[], false, None),
    classified_tool_fault_is_not_kept => (Some(101), None, true, true, &[], false, None),
    success_is_not_kept => (Some(0), None, false, true, &[], false, None),
    failed_listing_with_only_accepted_protected_is_kept => (Some(101), None, false, true,
        &["/bin/sleep (Protected)", "/bin/echo (Protected)"], true, None),
    failed_listing_with_protected_off_the_list_is_kept => (Some(101), None, false, true,
        &["/usr/libexec/helper (Protected)", "/usr/bin/sandbox-exec (Protected)"], true, None),
    failed_listing_with_trace_forbidden_is_not_kept => (Some(101), None, false, true,
        &["/usr/bin/cargo (TraceForbidden)"], false, None),
    failed_listing_with_cannot_start_copy_is_not_kept => (Some(101), None, false, true,
        &["/opt/tool (TracerCannotStart: cannot start traced copy: Operation not permitted (os error 1))"], false, None),
    success_with_protected_program_is_explained => (Some(0), None, false, true,
        &["/usr/libexec/helper (Protected)"], false, Some(true)),
    success_with_only_lost_read_is_not_explained => (Some(0), None, false, true,
        &["child (ReadLost)"], false, Some(false)),
    success_with_cannot_start_copy_is_not_explained => (Some(0), None, false, true,
        &["/opt/tool (TracerCannotStart: cannot start traced copy: Operation not permitted (os error 1))"], false, Some(false)),
}
