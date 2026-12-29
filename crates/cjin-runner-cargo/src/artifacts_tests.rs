// codechi:test zut
use crate::{artifacts::Artifacts, Cargo};
use cjin_cases::{JinConfig, TestCase, TestKind};
use cjin_execution::{Execution, TraceInputs};
use cjin_rows::{ReadRows, Row, RowSource, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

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
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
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
            code: None, stop: None, ended: None, named: &named, processes: &processes, created: &created, writes: &writes,
            reads: &mut reads, kinds: &mut kinds, rows: &mut rows, built: &mut built, programs: &mut programs,
            changed: &mut changed, refusal: &mut refusal, inputs_not_known: &mut inputs_not_known, shared: &mut shared,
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

#[cfg(unix)]
struct Present(PathBuf);

#[cfg(unix)]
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
        _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime) -> Option<String> { unreachable!() }
}

#[cfg(unix)]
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

#[cfg(unix)]
fn register_with_paths(
    top: &Path, read: &Path, kind: &'static str, tracked: &[&str], created: &[PathBuf], writes: &[PathBuf],
    program: bool, arrange: impl FnOnce(&mut Artifacts),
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
    let mut artifacts = Artifacts::default();
    artifacts.targets.insert(top.join("target"));
    artifacts.add(&output, producer).unwrap();
    arrange(&mut artifacts);
    let case = TestCase {
        id: "rs:p/unit/lib::t".into(), runner: "rs".into(),
        kind: TestKind::Cargo { root: "p".into(), kind: "unit".into(), target: "lib".into(), name: "t".into() },
    };
    let named = BTreeMap::new();
    let processes = BTreeMap::new();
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
        code: None, stop: None, ended: None, named: &named, processes: &processes, created: &created, writes: &writes,
        reads: &mut reads, kinds: &mut kinds, rows: &mut rows, built: &mut built, programs: &mut programs,
        changed: &mut changed, refusal: &mut refusal, inputs_not_known: &mut inputs_not_known, shared: &mut shared,
    };
    let mut learned = BTreeSet::new();
    let result = Artifacts::register(&artifacts, &cargo, &[&case], &output, trace, &mut learned);
    Registered { result, reads, programs, built, learned, refusal, changed, not_known: inputs_not_known.len() }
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
        let expected = rewritten.then(|| link.display().to_string());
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
    let found = register_with_paths(&top, &link, WT, &[], &[], std::slice::from_ref(&link), false, |_| {
        std::fs::write(&link, "written through link").unwrap();
    });
    assert!(found.result.is_ok());
    assert!(found.refusal.as_deref().is_some_and(|text| text.contains("opened Cargo output") && text.contains(&output.display().to_string())));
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
    let found = register_with_paths(&top, &link, WT, &[], &[], &[], true, |_| {});
    assert!(found.result.is_ok());
    let refusal = found.refusal.as_deref().unwrap_or("");
    assert!(refusal.contains(&link.display().to_string()) && refusal.contains("Cargo did not attribute"), "{refusal}");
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

#[cfg(unix)]
#[test]
fn register_leaves_a_non_output_read_through_a_link_outside_the_target_at_the_link() {
    let mut failures = Vec::new();
    for (name, aimed_at, candidate) in [
        ("into the target", "target/debug/notes", false),
        ("to a candidate", "target/debug/tool", true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let top = std::fs::canonicalize(dir.path()).unwrap();
        let aimed = top.join(aimed_at);
        let link = top.join("bin/link");
        std::fs::create_dir_all(aimed.parent().unwrap()).unwrap();
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::fs::write(&aimed, "not an output").unwrap();
        std::os::unix::fs::symlink(&aimed, &link).unwrap();
        let found = register_beside_an_output(&top, &link, WT, |artifacts| {
            if candidate {
                artifacts.candidates.insert(aimed.clone(), "p/bin/tool".into());
            }
        });
        let Registered { result, reads, built, learned, refusal, .. } = found;
        if result.is_err() || refusal.is_some() || reads != BTreeSet::from([link.clone()]) || !built.is_empty()
            || !learned.is_empty()
        {
            failures.push(format!("{name}: result {result:?}, refusal {refusal:?}, reads {reads:?}, \
                built {built:?}, learned {learned:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
