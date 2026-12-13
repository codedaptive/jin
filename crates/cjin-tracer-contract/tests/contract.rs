use cjin_tracer::{Traced, Tracer};
use cjin_tracer_procio::Procio;
use std::path::Path;
use std::time::Duration;

fn check(tracer: &dyn Tracer, dir: &Path) {
    let path = dir.join("input");
    let args = vec!["-c".into(), "read -r value < input; echo $value".into()];
    let run = tracer.trace("bash", &args, dir, &[], &[], Duration::from_secs(5), None);
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert_eq!(run.output.trim(), "value");
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.reads.contains(&path), "{:?}", run.reads);
    assert_eq!(run.kinds[&path], cjin_rows::WT);
}
#[test]
fn returns_exit_output_and_opened_path() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let path = dir.join("input");
    std::fs::write(&path, "value\n").unwrap();
    let result = Traced {
        code: Some(0),
        output: "value".into(),
        reads: [path.clone()].into(),
        kinds: [(path, cjin_rows::WT)].into(),
        ..Default::default()
    };
    check(&tracer_fake::Fake([result].into_iter().collect::<std::collections::VecDeque<_>>().into()), &dir);
    check(&Procio(observed), &dir);
}

/// Supply a process report at the adapter boundary. An outer macOS tracer owns child reports.
fn observed(spec: &procio::RunSpec, clean: &procio::CleanRun) -> procio::TracedRun {
    assert!(clean.scratch_home);
    assert_eq!(spec.limit, Some(Duration::from_secs(5)));
    assert_eq!(spec.cmd.program, "bash");
    let path = spec.cmd.cwd.as_ref().unwrap().join("input");
    std::fs::write(&spec.log, std::fs::read(&path).unwrap()).unwrap();
    procio::TracedRun {
        report: procio::RunReport { outcome: procio::Outcome::Exited { code: 0 }, wall: Duration::from_millis(20), cpu: None },
        read: [path.clone()].into(),
        kinds: [(path, procio::ReadKind::Open)].into(),
        unseen: vec![],
    }
}

/// The child opens a tracked file outside the test package. The enclosing proof registers this read.
#[test]
fn real_process_reports_ownership_of_the_read() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let args = vec!["-c".into(), "read -r line < LICENSE && echo \"$line\"".into()];
    let run = Procio(procio::run_traced).trace("bash", &args, root, &[], &[], Duration::from_secs(5), None);
    assert_eq!(run.code, Some(0), "{}", run.why);
    assert_eq!(run.output.trim(), "MIT License");
    if cfg!(target_os = "macos") && std::env::var_os("JIN_TRACE_DIR").is_some() {
        assert_eq!(run.unseen.len(), 1);
        assert!(run.unseen[0].ends_with("/bash (Protected)"), "{:?}", run.unseen);
        assert!(!run.reads.contains(&root.join("LICENSE")));
    } else {
        assert!(run.unseen.is_empty(), "{:?}", run.unseen);
        assert!(run.reads.contains(&root.join("LICENSE")));
    }
}
