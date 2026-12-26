// codechi:test zit
#![cfg(windows)]

use cjin_tracer::Tracer;
use cjin_tracer_procio::Procio;
use std::env;
use std::fs;
use std::path::PathBuf;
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
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn process_reads_keep_a_child_separate_from_its_parent() {
    let tmp = tempfile::tempdir().unwrap();
    let canonical = tmp.path().canonicalize().unwrap();
    let text = canonical.to_string_lossy();
    let plain = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let dir = match plain.strip_prefix(r"UNC\") {
        Some(unc) => PathBuf::from(format!(r"\\{unc}")),
        None => PathBuf::from(plain),
    };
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
