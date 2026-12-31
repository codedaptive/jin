// codechi:test zut
use crate::{artifacts::Artifacts, Cargo};
use cjin_cases::{JinConfig, TestCase, TestKind};
use cjin_execution::{Execution, TraceInputs};
use cjin_rows::{ReadRows, Row, RowSource, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[path = "bookkeeping_tests.rs"]
mod bookkeeping_tests;
#[path = "register_tests.rs"]
mod register_tests;

const TOP: &str = "/nonexistent-unreadable-cargo";

struct Source;

impl RowSource for Source {
    fn top(&self) -> &Path { Path::new(TOP) }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, match (kind, name) {
            ("stat", "target/denied") => "unreadable:",
            ("wt", "target/locked") => "unreadable:3:1.000000000",
            ("stat", "target/kept") => "f",
            ("stat", "target/gone") => "-",
            _ => panic!("unexpected read: {kind} {name}"),
        })
    }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

#[test]
fn register_keeps_an_unreadable_target_read_as_a_row_instead_of_refusing() {
    let top = Path::new(TOP);
    let config = JinConfig::default();
    let tracked = BTreeSet::new();
    let tracer = tracer_fake::Fake::new([]);
    let state = top.join("state");
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &Source, state: &state,
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let cargo = Cargo::new(ctx);
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let launched = top.join("bin/harness");
    let mut failures = Vec::new();
    for (name, kind, refused, expected) in [
        ("denied", STAT, false, vec![Row::new("stat", "target/denied", "unreadable:")]),
        ("locked", WT, false, vec![Row::new("wt", "target/locked", "unreadable:3:1.000000000")]),
        ("kept", STAT, true, vec![]),
        ("gone", STAT, false, vec![]),
    ] {
        let path = top.join("target").join(name);
        let named = BTreeMap::new();
        let processes = BTreeMap::new();
        let created = BTreeSet::new();
        let writes = BTreeSet::new();
        let mut reads = BTreeSet::from([path.clone()]);
        let mut kinds = BTreeMap::from([(path.clone(), kind)]);
        let mut rows = Vec::new();
        let mut built = Vec::new();
        let mut programs = BTreeMap::new();
        let mut changed = None;
        let mut refusal = None;
        let mut inputs_not_known = Vec::new();
        let mut shared = BTreeSet::new();
        let trace = TraceInputs {
            code: None, output: "", stop: None, ended: None, named: &named, processes: &processes, created: &created, writes: &writes,
            reads: &mut reads, failed_reads: &mut BTreeSet::new(), kinds: &mut kinds, rows: &mut rows, built: &mut built,
            programs: &mut programs, changed: &mut changed, refusal: &mut refusal,
            inputs_not_known: &mut inputs_not_known, shared: &mut shared,
        };
        let mut learned = BTreeSet::new();
        let registered = Artifacts::register(&artifacts, &cargo, &[&case], &launched, trace, &mut learned);
        assert!(registered.is_ok(), "{name}: register failed: {registered:?}");
        let attributed = refusal.as_deref().is_some_and(|text| text.contains("did not attribute"));
        if refusal.is_some() != refused || (refused && !attributed) || built != expected {
            failures.push(format!("{name}: refusal {refusal:?}, built {built:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn write_set_keeps_partial_names_and_canonicalizes_the_rest() {
    let partial = PathBuf::from("target/partial");
    let resolved = PathBuf::from("target/resolved");
    let writes = BTreeSet::from([partial.clone(), resolved]);
    let unresolved = BTreeSet::from([&partial]);
    let canonical = |path: &Path| Path::new("canonical").join(path);
    assert_eq!(
        Artifacts::write_set(&writes, &unresolved, canonical),
        BTreeSet::from([partial, PathBuf::from("canonical/target/resolved")]),
    );
}

#[test]
fn register_preserves_unresolved_reads_for_the_rows_source() {
    let top = Path::new(TOP);
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &Source, state: top,
        tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    let probe = top.join("target/blocked\0parent/probe");
    let write = top.join("target/blocked\0parent/output");
    let program = top.join("target/tool");
    let mut reads = BTreeSet::from([probe.clone(), write.clone(), program.clone()]);
    let mut kinds = BTreeMap::from([(probe.clone(), STAT), (write.clone(), WT), (program.clone(), WT)]);
    let mut programs = BTreeMap::from([(program.clone(), "hash".into())]);
    let process = cjin_tracer::Process {
        paths: kinds.clone(), unresolved: [program.clone()].into(), ..Default::default()
    };
    let mut refusal = None;
    let trace = TraceInputs {
        code: None, output: "", stop: None, ended: None, named: &BTreeMap::new(), processes: &BTreeMap::from([(1, process)]),
        created: &BTreeSet::new(), writes: &BTreeSet::from([write.clone()]), reads: &mut reads,
        failed_reads: &mut BTreeSet::new(), kinds: &mut kinds, programs: &mut programs, rows: &mut Vec::new(), built: &mut Vec::new(), changed: &mut None,
        refusal: &mut refusal, inputs_not_known: &mut Vec::new(), shared: &mut BTreeSet::new(),
    };
    artifacts.register(&Cargo::new(ctx), &[&case], &top.join("harness"), trace, &mut BTreeSet::new()).unwrap();
    assert!(refusal.unwrap().contains("output"));
    assert_eq!(reads, BTreeSet::from([probe, write, program.clone()]));
    assert!(programs.contains_key(&program));
}

#[test]
fn register_refuses_an_unresolved_process_and_run_write_under_target() {
    let top = Path::new(TOP);
    let write = top.join("target/kept");
    let evaluator = Present(top.to_path_buf());
    let ctx = Execution {
        config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &evaluator, state: top,
        tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    let process = cjin_tracer::Process {
        writes: [write.clone()].into(), unresolved: [write.clone()].into(), ..Default::default()
    };
    let mut refusal = None;
    let trace = TraceInputs {
        code: None, output: "", stop: None, ended: None, named: &BTreeMap::new(), processes: &BTreeMap::from([(1, process)]),
        created: &BTreeSet::new(), writes: &BTreeSet::from([write.clone()]),
        reads: &mut BTreeSet::from([write.clone()]), failed_reads: &mut BTreeSet::from([write.clone()]),
        kinds: &mut BTreeMap::from([(write.clone(), WT)]), rows: &mut Vec::new(), built: &mut Vec::new(),
        programs: &mut BTreeMap::new(), changed: &mut None, refusal: &mut refusal,
        inputs_not_known: &mut Vec::new(), shared: &mut BTreeSet::new(),
    };
    artifacts.register(&Cargo::new(ctx), &[&case], &top.join("harness"), trace, &mut BTreeSet::new()).unwrap();
    assert_eq!(refusal.as_deref(), Some("rs:p/unit/lib::t writes /nonexistent-unreadable-cargo/target/kept, which Cargo did not attribute to a target."));
}

struct Present(PathBuf);

impl RowSource for Present {
    fn top(&self) -> &Path { &self.0 }
    fn private(&self, _: &Path) -> bool { false }
    fn declared_outside(&self, _: &Path) -> bool { false }
    fn forget(&self) {}
    fn now(&self, kind: &str, name: &str) -> Row {
        Row::new(kind, name, if name == "target/loop" { "unreadable:" } else { "f" })
    }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

struct Registered {
    result: Result<(), cjin_runner::StepFault>,
    reads: BTreeSet<PathBuf>,
    programs: BTreeMap<PathBuf, String>,
    built: Vec<Row>,
    learned: BTreeSet<String>,
    refusal: Option<String>,
    changed: Option<String>,
    not_known: usize,
}

#[cfg(unix)]
fn register_beside_an_output(top: &Path, read: &Path, kind: &'static str, arrange: impl FnOnce(&mut Artifacts)) -> Registered {
    register_with_paths(top, read, kind, &[], &[], &[], false, arrange)
}

fn register_with_paths(
    top: &Path, read: &Path, kind: &'static str, tracked: &[&str], created: &[PathBuf], writes: &[PathBuf],
    program: bool, arrange: impl FnOnce(&mut Artifacts),
) -> Registered {
    register_configured(top, read, kind, tracked, created, writes, program, None, false, arrange)
}

fn register_configured(
    top: &Path, read: &Path, kind: &'static str, tracked: &[&str], created: &[PathBuf], writes: &[PathBuf],
    program: bool, staging: Option<cjin_runner::RunFolder>, cargo_process: bool, arrange: impl FnOnce(&mut Artifacts),
) -> Registered {
    register_configured_with_unresolved(top, read, kind, tracked, created, writes, program, staging, cargo_process, &[], arrange)
}

fn register_configured_with_unresolved(
    top: &Path, read: &Path, kind: &'static str, tracked: &[&str], created: &[PathBuf], writes: &[PathBuf],
    program: bool, staging: Option<cjin_runner::RunFolder>, cargo_process: bool, unresolved: &[PathBuf],
    arrange: impl FnOnce(&mut Artifacts),
) -> Registered {
    use crate::products::Producer;
    let output = top.join("target/debug/liba.rlib");
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();
    std::fs::write(&output, "built").unwrap();
    let message = serde_json::json!({ "reason": "compiler-artifact", "package_id": "a 0.1.0 (path+file:///work/a)",
        "target": {"kind": ["lib"], "name": "a", "src_path": top.join("a/src/lib.rs")},
        "profile": {"test": false}, "filenames": [&output] });
    let producer = Producer::new("a", top, &message, &output, top, &top.join("target")).unwrap();
    let config = JinConfig::default();
    let tracked = tracked.iter().map(|name| (*name).to_owned()).collect();
    let tracer = tracer_fake::Fake::new([]);
    let state = top.join("state");
    let evaluator = Present(top.to_path_buf());
    let ctx = Execution { config: &config, tracked: &tracked, evaluator: &evaluator, state: &state,
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let cargo = Cargo::new(ctx);
    if let Some(staging) = staging {
        assert!(cargo.staging.set(Ok(staging)).is_ok());
    }
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    artifacts.add(&output, producer).unwrap();
    arrange(&mut artifacts);
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let named = BTreeMap::new();
    let processes = if cargo_process {
        BTreeMap::from([(1, cjin_tracer::Process {
            image: PathBuf::from("cargo"), paths: BTreeMap::from([(read.to_path_buf(), kind)]),
            writes: writes.iter().cloned().collect(), unresolved: unresolved.iter().cloned().collect(), ..Default::default()
        })])
    } else { BTreeMap::new() };
    let created = created.iter().cloned().collect();
    let writes = writes.iter().cloned().collect();
    let mut reads = BTreeSet::from([read.to_path_buf()]);
    let mut kinds = BTreeMap::from([(read.to_path_buf(), kind)]);
    let mut rows = Vec::new();
    let mut built = Vec::new();
    let mut programs = if program { BTreeMap::from([(read.to_path_buf(), "program".into())]) } else { BTreeMap::new() };
    let mut changed = None;
    let mut refusal = None;
    let mut inputs_not_known = Vec::new();
    let mut shared = BTreeSet::new();
    let trace = TraceInputs {
        code: None, output: "", stop: None, ended: None, named: &named, processes: &processes, created: &created, writes: &writes,
        reads: &mut reads, failed_reads: &mut BTreeSet::new(), kinds: &mut kinds, rows: &mut rows, built: &mut built,
        programs: &mut programs, changed: &mut changed, refusal: &mut refusal,
        inputs_not_known: &mut inputs_not_known, shared: &mut shared,
    };
    let mut learned = BTreeSet::new();
    let launched = if cargo_process { PathBuf::from(crate::cargo()) } else { output };
    let result = Artifacts::register(&artifacts, &cargo, &[&case], &launched, trace, &mut learned);
    Registered { result, reads, programs, built, learned, refusal, changed, not_known: inputs_not_known.len() }
}

#[test]
fn register_skips_a_missing_write_under_a_created_folder() {
    let top = Path::new(TOP);
    let created = top.join("target/new");
    let write = created.join("output");
    let evaluator = Present(top.to_path_buf());
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    for (label, created_paths, skipped) in [
        ("created ancestor", BTreeSet::from([created]), true),
        ("no created ancestor", BTreeSet::new(), false),
    ] {
        let ctx = Execution {
            config: &JinConfig::default(), tracked: &BTreeSet::new(), evaluator: &evaluator, state: top,
            tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let mut reads = BTreeSet::from([write.clone()]);
        let mut built = Vec::new();
        let mut refusal = None;
        let trace = TraceInputs {
            code: None, output: "", stop: None, ended: None, named: &BTreeMap::new(), processes: &BTreeMap::new(),
            created: &created_paths, writes: &BTreeSet::from([write.clone()]),
            reads: &mut reads, failed_reads: &mut BTreeSet::new(),
            kinds: &mut BTreeMap::from([(write.clone(), WT)]), rows: &mut Vec::new(), built: &mut built,
            programs: &mut BTreeMap::new(), changed: &mut None, refusal: &mut refusal,
            inputs_not_known: &mut Vec::new(), shared: &mut BTreeSet::new(),
        };
        let result = artifacts.register(&Cargo::new(ctx), &[&case], &top.join("harness"), trace, &mut BTreeSet::new());
        assert!(result.is_ok(), "{label}: {result:?}");
        assert!(built.is_empty(), "{label}: {built:?}");
        if skipped {
            assert_eq!(refusal, None, "{label}");
            assert_eq!(reads, BTreeSet::from([write.clone()]), "{label}");
        } else {
            assert_eq!(refusal, Some(format!(
                "rs:p/unit/lib::t reads {}, which Cargo did not attribute to a target.",
                write.display()
            )), "{label}");
            assert!(reads.is_empty(), "{label}");
        }
    }
}

#[test]
fn register_refuses_an_existing_process_write_without_a_cargo_target() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let write = top.join("target/debug/unattributed");
    std::fs::create_dir_all(write.parent().unwrap()).unwrap();
    std::fs::write(&write, "output").unwrap();
    let found = register_configured_with_unresolved(&top, &write, WT, &[], &[], std::slice::from_ref(&write),
        false, None, true, std::slice::from_ref(&write), |_| {});
    assert!(found.result.is_ok());
    assert_eq!(found.refusal, Some(format!(
        "rs:p/unit/lib::t writes {}, which Cargo did not attribute to a target.", write.display()
    )));
}

#[cfg(unix)]
#[test]
fn register_attributes_a_read_through_a_final_symlink_to_the_known_output() {
    let mut failures = Vec::new();
    for (name, link_at, rewritten) in [
        ("link in the target", "target/debug/link", false),
        ("link outside the target", "bin/link", false),
        ("link in the target, output rewritten", "target/debug/link", true),
        ("link outside the target, output rewritten", "bin/link", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let top = std::fs::canonicalize(dir.path()).unwrap();
        let output = top.join("target/debug/liba.rlib");
        let link = top.join(link_at);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&output, &link).unwrap();
        let found = register_beside_an_output(&top, &link, WT, |_| {
            if rewritten {
                std::fs::write(&output, "rebuilt with other bytes").unwrap();
            }
        });
        let Registered { result, reads, built, refusal, changed, not_known, .. } = found;
        assert!(result.is_ok(), "{name}: register failed: {result:?}");
        let expected = rewritten.then(|| format!("{} (reaches {})", link.display(), output.display()));
        if refusal.is_some() || !reads.is_empty() || !built.is_empty() || not_known != 0 || changed != expected {
            failures.push(format!("{name}: refusal {refusal:?}, reads {reads:?}, built {built:?}, \
                not known {not_known}, changed {changed:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[cfg(unix)]
#[test]
fn register_identifies_a_write_through_a_final_link() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let output = top.join("target/debug/liba.rlib");
    let link = top.join("link");
    std::os::unix::fs::symlink(&output, &link).unwrap();
    let alias = top.join("alias");
    std::os::unix::fs::symlink(&top, &alias).unwrap();
    let raw = alias.join("link");
    let found = register_with_paths(&top, &raw, WT, &[], &[], std::slice::from_ref(&raw), false, |_| {
        std::fs::write(&raw, "written through link").unwrap();
    });
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains("opened Cargo output")
        && refusal.contains(&format!("{} (reaches {})", link.display(), output.display())), "{refusal}");
}

#[cfg(unix)]
#[test]
fn register_uses_the_key_for_a_missed_program() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("target/debug/tool");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, "program").unwrap();
    let link = top.join("tool-link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let alias = top.join("alias");
    std::os::unix::fs::symlink(&top, &alias).unwrap();
    let found = register_with_paths(&top, &alias.join("tool-link"), WT, &[], &[], &[], true, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains(&format!("{} (reaches {})", link.display(), target.display()))
        && refusal.contains("Cargo did not attribute"), "{refusal}");
    assert!(found.programs.is_empty());
    assert!(found.reads.is_empty());
}

#[cfg(unix)]
#[test]
fn register_finds_a_candidate_through_a_final_link() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let target = top.join("candidate");
    std::fs::write(&target, "program").unwrap();
    let link = top.join("candidate-link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let found = register_with_paths(&top, &link, WT, &["candidate-link"],
        std::slice::from_ref(&target), std::slice::from_ref(&target), true, |artifacts| {
            artifacts.candidates.insert(target.clone(), "candidate-id".into());
        });
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert_eq!(found.learned, BTreeSet::from(["candidate-id".into()]));
    assert!(found.reads.is_empty());
    assert!(found.programs.is_empty());
}

#[cfg(unix)]
#[test]
fn register_keeps_a_tracked_link_when_its_output_target_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let output = top.join("target/debug/liba.rlib");
    let link = top.join("tracked-link");
    std::os::unix::fs::symlink(&output, &link).unwrap();
    let found = register_with_paths(&top, &link, WT, &["tracked-link"], &[output.clone()], &[output], false, |_| {});
    assert!(found.result.is_ok());
    assert!(found.refusal.is_none(), "{:?}", found.refusal);
    assert_eq!(found.reads, BTreeSet::from([link]));
}

#[cfg(unix)]
#[test]
fn register_refuses_a_write_to_a_looping_final_link_under_the_target() {
    let dir = tempfile::tempdir().unwrap();
    let top = std::fs::canonicalize(dir.path()).unwrap();
    let link = top.join("target/loop");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("loop", &link).unwrap();
    let found = register_with_paths(&top, &link, WT, &[], &[], std::slice::from_ref(&link), false, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains(&link.display().to_string()) && refusal.contains("Cargo did not attribute"), "{refusal}");
}

#[cfg(unix)]
#[test]
fn register_keeps_a_looping_link_read_under_the_target_as_an_unreadable_row() {
    let mut failures = Vec::new();
    for kind in [STAT, WT] {
        let dir = tempfile::tempdir().unwrap();
        let top = std::fs::canonicalize(dir.path()).unwrap();
        let link = top.join("target/loop");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("loop", &link).unwrap();
        let Registered { result, reads, built, refusal, .. } = register_beside_an_output(&top, &link, kind, |_| {});
        let expected = vec![Row::new(kind, "target/loop", "unreadable:")];
        if result.is_err() || refusal.is_some() || !reads.is_empty() || built != expected {
            failures.push(format!("{kind}: result {result:?}, refusal {refusal:?}, reads {reads:?}, built {built:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
