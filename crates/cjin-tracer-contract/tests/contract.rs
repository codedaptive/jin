use cjin_tracer::{Traced, Tracer};
use cjin_tracer_procio::Procio;
use std::path::Path;
use std::time::Duration;

fn check(tracer: &dyn Tracer, dir: &Path, input: &str, expected: &str) -> Traced {
    let path = dir.join(input);
    let args = vec!["-c".into(), r#"read -r value < "$1" && echo "$value""#.into(), "bash".into(), input.into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let run = tracer.trace("bash", &args, dir, &[], &[], Duration::from_secs(5), tools);
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert_eq!(run.output.trim(), expected);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.reads.contains(&path), "{:?}", run.reads);
    assert_eq!(run.kinds[&path], cjin_rows::WT);
    run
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
    check(&tracer_fake::Fake::new([result]), &dir, "input", "value");
    check(&Procio, &dir, "input", "value");
}

#[test]
fn real_process_reports_ownership_of_the_read() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    check(&Procio, root, "LICENSE", "MIT License");
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    std::fs::write(dir.join("second"), "separate\n").unwrap();
    let next = check(&Procio, &dir, "second", "separate");
    assert!(!next.reads.contains(&root.join("LICENSE")), "sibling trace leaked into this run");
}

#[cfg(unix)]
#[test]
fn reports_a_live_child_separately_from_the_exit_code() {
    let tmp = tempfile::tempdir().unwrap();
    let fake = tracer_fake::Fake::new([Traced { code: Some(0), output: "123".into(), leftovers: vec![123], ..Default::default() }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "sleep 20 & echo $!".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace("bash", &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0));
        assert_eq!(run.leftovers.len(), 1);
        assert_eq!(run.leftovers[0], run.output.trim().parse::<u32>().unwrap());
    }
}
