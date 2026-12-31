// codechi:test zit
#![cfg(windows)]

use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::env;
use std::fs;
use std::process::Command;
use std::time::Duration;

const HELPER: [&str; 4] = ["--exact", "trace_helper", "--ignored", "--nocapture"];

#[test]
#[ignore]
fn trace_helper() {
    match env::var("JIN_TRACE_HELPER").as_deref() {
        Ok("parent") => {
            fs::read("a").unwrap();
            let status = Command::new(env::current_exe().unwrap())
                .args(HELPER)
                .env("JIN_TRACE_HELPER", "child")
                .status()
                .unwrap();
            assert!(status.success(), "child helper failed: {status}");
        }
        Ok("child") => {
            fs::read("b").unwrap();
        }
        Ok("remove rename") => {
            fs::remove_file("removed.txt").unwrap();
            fs::rename("from.txt", "to.txt").unwrap();
        }
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn removes_and_renames_are_recorded_on_windows() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let removed = dir.join("removed.txt");
    let from = dir.join("from.txt");
    let to = dir.join("to.txt");
    fs::write(&removed, b"data").unwrap();
    fs::write(&from, b"data").unwrap();
    let run = Procio.trace(
        env::current_exe().unwrap().as_os_str(), &HELPER.map(String::from), &dir, &[],
        &[("JIN_TRACE_HELPER".into(), "remove rename".into())], Duration::from_secs(60), None,
    );
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    let key = |path: &std::path::Path| plain_path::key(path, |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent)
        .unwrap().to_string_lossy().to_lowercase();
    assert!(run.removed.iter().any(|path| key(path) == key(&removed)), "{:?}", run.removed);
    assert!(run.renamed.iter().any(|(dst, src)| key(dst) == key(&to) && key(src) == key(&from)));
    assert!(run.processes.values().any(|p| p.removed.iter().any(|path| key(path) == key(&removed))));
    assert!(run.processes.values().any(|p| p.renamed.iter().any(|(dst, src)| key(dst) == key(&to) && key(src) == key(&from))));
    assert!(run.unresolved_removed.is_empty());
    assert!(run.unresolved_rename_from.is_empty());
    assert!(run.unresolved_rename_to.is_empty());
    for process in run.processes.values() {
        assert!(process.unresolved_removed.is_empty());
        assert!(process.unresolved_rename_from.is_empty());
        assert!(process.unresolved_rename_to.is_empty());
    }
}

#[test]
fn process_reads_keep_a_child_separate_from_its_parent() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let (a, b) = (dir.join("a"), dir.join("b"));
    fs::write(&a, "parent").unwrap();
    fs::write(&b, "child").unwrap();
    let run = Procio.trace(
        env::current_exe().unwrap().as_os_str(),
        &HELPER.map(String::from),
        &dir,
        &[],
        &[("JIN_TRACE_HELPER".into(), "parent".into())],
        Duration::from_secs(60),
        None,
    );
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert!(run.reads.contains(&a), "{:?}", run.reads);
    assert_eq!(run.kinds.get(&a).copied().unwrap_or(cjin_rows::WT), cjin_rows::WT);
    let child = run.processes.values().find(|p| p.paths.contains_key(&b)).unwrap();
    let parent = &run.processes[&child.parent];
    assert!(parent.paths.contains_key(&a) && !parent.paths.contains_key(&b));
}
