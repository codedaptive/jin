// codechi:test zit
#![cfg(unix)]
use cjin_tracer::{Traced, Tracer};
use cjin_tracer_procio::Procio;
use std::path::Path;
use std::ffi::OsStr;
use std::time::Duration;

#[test]
fn a_child_owns_only_the_directory_it_successfully_created() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let new = dir.join("new");
    let old = dir.join("old");
    std::fs::create_dir(&old).unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), created: [new.clone()].into(), reads: [new.clone()].into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "mkdir new && ! mkdir old".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{}", run.output);
        assert!(run.created.contains(&new) && run.reads.contains(&new), "{:?}", run.created);
        assert!(!run.created.contains(&old));
    }
}

#[test]
fn ordinary_creates_survive_rewrites_and_removal_but_overwrites_are_not_creates() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let new = dir.join("new");
    let old = dir.join("old");
    std::fs::write(&old, "before").unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), created: [new.clone()].into(), writes: [new.clone(), old.clone()].into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "echo first > new && echo second > new && echo edit > old && rm new".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{}", run.output);
        assert!(run.created.contains(&new) && run.writes.contains(&new), "{:?}", run.created);
        assert!(!run.created.contains(&old) && run.writes.contains(&old));
    }
}
