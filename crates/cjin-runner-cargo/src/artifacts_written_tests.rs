// codechi:test zit
use crate::artifacts::Artifacts;
use crate::products::Producer;
use crate::Cargo;
use cjin_cases::JinConfig;
use cjin_execution::Execution;
use cjin_rows::{BeforeRun, ReadRows, Recorded, Row, RowSource, UNCHECKED, WT};
use cjin_store::BuildReads;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};
use store_memory::Memory;

struct Disk(PathBuf);

impl RowSource for Disk {
    fn top(&self) -> &Path { &self.0 }
    fn now(&self, kind: &str, name: &str) -> Row {
        let hash = match name {
            "target/debug/out" => "c0ffee",
            "target/debug/build/a-1/build-script-build" => "b5c41f",
            _ => "0dd",
        };
        Row::new(kind, name, hash)
    }
    fn private(&self, _: &Path) -> bool { unreachable!() }
    fn declared_outside(&self, _: &Path) -> bool { unreachable!() }
    fn forget(&self) { unreachable!() }
    fn current(&self, _: &Row) -> String { unreachable!() }
    fn list_rows(&self, _: &str) -> Vec<Row> { unreachable!() }
    fn rows_from_reads(&self, _: &BTreeSet<PathBuf>, _: &BTreeMap<PathBuf, &'static str>,
        _: &BTreeSet<PathBuf>, _: &BTreeSet<String>, _: &BTreeSet<PathBuf>) -> ReadRows { unreachable!() }
    fn changed_since(&self, _: &[Row], _: SystemTime, _: Option<&cjin_rows::RunEvidence>) -> Option<String> { unreachable!() }
}

fn producer(name: &str) -> Producer {
    let path = PathBuf::from(format!("/work/target/debug/lib{name}.rlib"));
    let message = json!({
        "reason": "compiler-artifact", "package_id": "a 0.1.0 (path+file:///work/a)",
        "target": {"kind": ["lib"], "name": name, "src_path": "/work/a/src/lib.rs"},
        "profile": {"test": false}, "filenames": [path.to_string_lossy()],
    });
    Producer::new("a", Path::new("/work"), &message, &path, Path::new("/work"), Path::new("/work/target")).unwrap()
}

#[test]
fn a_registered_binary_reads_the_outputs_its_unit_last_wrote() {
    let out = "target/debug/out";
    let script = "target/debug/build/a-1/build-script-build";
    let rows: [(&str, bool, &str, Option<&str>, &str, &str, usize, Recorded<'static>); 9] = [
        ("saved output", true, "a", Some(out), "binary", out, 1, Recorded::Hash("c0ffee")),
        ("not saved name", true, "a", Some(out), "binary", "target/debug/other", 1, Recorded::Missing),
        ("never saved", true, "a", None, "binary", "binary", 1, Recorded::Uncomparable),
        ("saved empty", true, "a", Some(""), "binary", "binary", 0, Recorded::Missing),
        ("other unit's list", true, "b", Some(out), "binary", "binary", 1, Recorded::Uncomparable),
        ("no build store", false, "a", Some(out), "binary", out, 0, Recorded::Missing),
        ("binary not registered", true, "a", Some(out), "other", out, 0, Recorded::Missing),
        ("build-script unit in the closure", true, "s", Some(script), "binary", script, 1, Recorded::Hash("b5c41f")),
        ("unit outside the closure", true, "b", Some(script), "binary", "binary", 1, Recorded::Uncomparable),
    ];
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::new();
    let taken = SystemTime::UNIX_EPOCH;
    let dir = tempfile::tempdir().unwrap();
    let disk = Disk(dir.path().canonicalize().unwrap());
    let binary = dir.path().join("binary");
    std::fs::write(&binary, b"binary").unwrap();
    std::fs::write(dir.path().join("other"), b"other").unwrap();
    let mut artifacts = Artifacts::default();
    let mut registered = producer("a");
    registered.closure.push(producer("s").unit);
    artifacts.add(&binary, registered).unwrap();
    let mut failures = Vec::new();
    for (case, reads, saved_for, saved, asked, name, count, want) in rows {
        let memory = Memory::default();
        if saved_for == "s" {
            memory.save_build_writes(&producer("a").unit, &[]).unwrap();
        } else {
            memory.save_build_writes(&producer("s").unit, &[]).unwrap();
        }
        if let Some(saved) = saved {
            let files = if saved.is_empty() { vec![] } else { vec![saved.into()] };
            memory.save_build_writes(&producer(saved_for).unit, &files).unwrap();
        }
        let ctx = Execution {
            config: &config, tracked: &tracked, evaluator: &disk, state: Path::new("/work/state"),
            tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let cargo = Cargo::new(ctx);
        let cargo = if reads { cargo.with_build_reads(&memory) } else { cargo };
        let written = artifacts.written(&cargo, &dir.path().join(asked)).unwrap();
        let before = BeforeRun::new(&written, taken);
        let got = before.recorded(name, taken + Duration::from_secs(1));
        if want == Recorded::Uncomparable && written != [Row::new(WT, "binary", UNCHECKED)] {
            failures.push(format!("{case}: expected an unchecked binary row, got {written:?}"));
        }
        if written.len() != count || got != want {
            failures.push(format!("{case}: got {got:?} from {written:?}, expected {want:?} from {count} rows"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn unwritten_binary_uses_its_inside_or_outside_row() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().join("repo");
    std::fs::create_dir(&top).unwrap();
    let top = top.canonicalize().unwrap();
    let outside = dir.path().join("outside");
    let inside = top.join("inside");
    std::fs::write(&outside, b"outside").unwrap();
    std::fs::write(&inside, b"inside").unwrap();
    let outside = outside.canonicalize().unwrap();
    let disk = Disk(top);
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::new();
    let memory = Memory::default();
    let ctx = Execution {
        config: &config, tracked: &tracked, evaluator: &disk, state: Path::new("/work/state"),
        tracer: &tracer, tools: None, events: None,
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let cargo = Cargo::new(ctx).with_build_reads(&memory);
    let mut artifacts = Artifacts::default();
    artifacts.add(&inside, producer("a")).unwrap();
    artifacts.add(&outside, producer("a")).unwrap();
    let check = |binary: &Path, expected: Row| {
        assert_eq!(artifacts.written(&cargo, binary).unwrap(), vec![expected], "{}", binary.display());
    };
    check(&inside, Row::new(WT, "inside", UNCHECKED));
    check(&outside, Row::new(cjin_rows::OUT, plain_path::plain(&outside).to_string_lossy(), UNCHECKED));
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let to_inside = dir.path().join("to-inside");
        let to_outside = disk.top().join(r"to\outside");
        let outside_link = outside.with_file_name(r"outside\link");
        symlink(&inside, &to_inside).unwrap();
        symlink(&outside, &to_outside).unwrap();
        symlink(&outside, &outside_link).unwrap();
        check(&to_inside, Row::new(WT, "inside", UNCHECKED));
        check(&disk.top().join(r"../repo/to\outside"), Row::new(WT, r"to\outside", UNCHECKED));
        check(
            &disk.top().join(r"../outside\link"),
            Row::new(cjin_rows::OUT, outside_link.to_string_lossy(), UNCHECKED),
        );
    }
}

struct Changing(AtomicUsize);

impl RowSource for Changing {
    fn top(&self) -> &Path { Path::new("/work") }
    fn now(&self, kind: &str, name: &str) -> Row {
        let call = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        Row::new(kind, name, format!("h{call}"))
    }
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
fn each_call_reads_the_saved_outputs_bytes_again() {
    let out = "target/debug/out";
    let config = JinConfig::default();
    let tracer = tracer_fake::Fake::new([]);
    let tracked = BTreeSet::new();
    let taken = SystemTime::UNIX_EPOCH;
    let started = taken + Duration::from_secs(1);
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("binary");
    std::fs::write(&binary, b"binary").unwrap();
    let mut artifacts = Artifacts::default();
    artifacts.add(&binary, producer("a")).unwrap();
    let memory = Memory::default();
    memory.save_build_writes(&producer("a").unit, &[out.into()]).unwrap();
    let source = Changing(AtomicUsize::new(0));
    let ctx = Execution {
        config: &config, tracked: &tracked, evaluator: &source, state: Path::new("/work/state"),
        tracer: &tracer, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let cargo = Cargo::new(ctx).with_build_reads(&memory);
    let first = artifacts.written(&cargo, &binary).unwrap();
    let second = artifacts.written(&cargo, &binary).unwrap();
    assert_eq!(BeforeRun::new(&first, taken).recorded(out, started), Recorded::Hash("h1"));
    assert_eq!(BeforeRun::new(&second, taken).recorded(out, started), Recorded::Hash("h2"));
}
