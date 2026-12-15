#![cfg(unix)]
use cjin_tracer::{Traced, Tracer};
use cjin_tracer_procio::Procio;
use std::path::Path;
use std::time::Duration;

#[test]
fn a_child_owns_only_the_directory_it_successfully_created() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().canonicalize().unwrap();
    let new = dir.join("new");
    let old = dir.join("old");
    std::fs::create_dir(&old).unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), created: [new.clone()].into(), reads: [new.clone()].into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "mkdir new && ! mkdir old".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace("bash", &args, &dir, &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{}", run.output);
        assert!(run.created.contains(&new) && run.reads.contains(&new), "{:?}", run.created);
        assert!(!run.created.contains(&old));
    }
}
