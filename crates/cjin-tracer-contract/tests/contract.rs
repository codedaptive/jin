// codechi:test zit
#[cfg(unix)]
use cjin_tracer::{Traced, Tracer};
#[cfg(unix)]
use cjin_tracer_procio::Procio;
#[cfg(unix)]
use std::path::Path;
#[cfg(unix)]
use std::ffi::OsStr;
#[cfg(unix)]
use std::time::{Duration, Instant};

#[cfg(unix)]
fn check(tracer: &dyn Tracer, dir: &Path, input: &str, expected: &str) -> Traced {
    let path = dir.join(input);
    let args = vec!["-c".into(), r#"read -r value < "$1" && echo "$value""#.into(), "bash".into(), input.into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let run = tracer.trace(OsStr::new("bash"), &args, dir, &[], &[], Duration::from_secs(5), tools);
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert_eq!(run.output.trim(), expected);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.reads.contains(&path), "{:?}", run.reads);
    assert_eq!(run.kinds[&path], cjin_rows::WT);
    run
}

#[cfg(unix)]
#[test]
fn procio_reports_whether_the_program_started() {
    let tmp = tempfile::tempdir().unwrap();
    let missing = tmp.path().join("missing-program");
    for (program, args, expected) in [
        (missing.as_os_str(), Vec::<String>::new(), true),
        (OsStr::new("bash"), vec!["-c".into(), "exit 0".into()], false),
    ] {
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let result = Procio.trace(program, &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(result.fault.is_some(), expected, "{program:?}: {}", result.why);
        if !expected { assert_eq!(result.code, Some(0)); }
    }
}

#[cfg(unix)]
#[test]
fn returns_exit_output_and_opened_path() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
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
    let before = Instant::now();
    let real = check(&Procio, &dir, "input", "value");
    let after = Instant::now();
    let seen = real.seen.expect("the root exit was not seen");
    assert!((before..=after).contains(&seen));
}

#[cfg(unix)]
#[test]
fn real_process_reports_ownership_of_the_read() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    check(&Procio, root, "LICENSE", "MIT License");
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    std::fs::write(dir.join("second"), "separate\n").unwrap();
    let next = check(&Procio, &dir, "second", "separate");
    assert!(!next.reads.contains(&root.join("LICENSE")), "sibling trace leaked into this run");
}

#[cfg(unix)]
#[test]
fn a_run_with_no_stop_is_not_ended_by_jin() {
    let tmp = tempfile::tempdir().unwrap();
    let fake = tracer_fake::Fake::new([Traced { code: Some(0), ..Default::default() }]);
    let args = ["-c".into(), "exit 0".into()];
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let run = tracer.trace(OsStr::new("bash"), &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
        assert!(!run.ended_by_jin);
    }
}

#[cfg(unix)]
#[test]
fn a_live_child_does_not_change_the_exit_code() {
    let tmp = tempfile::tempdir().unwrap();
    let fake = tracer_fake::Fake::new([Traced { code: Some(0), ..Default::default() }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "sleep 20 &".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0));
    }
}

#[cfg(unix)]
#[test]
fn a_successful_write_open_is_also_a_content_read() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let path = dir.join("output");
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0),
        reads: [path.clone()].into(),
        writes: [path.clone()].into(),
        kinds: [(path.clone(), cjin_rows::WT)].into(),
        ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "echo value > output && read -r value < output".into()];
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin")));
        assert_eq!(run.code, Some(0));
        assert!(run.writes.contains(&path), "{:?}", run.writes);
        assert!(run.reads.contains(&path));
        assert_eq!(run.kinds[&path], cjin_rows::WT);
    }
}

#[cfg(unix)]
#[test]
fn process_reads_keep_a_child_separate_from_its_parent() {
    let dir = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(dir.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let (a, b) = (dir.join("a"), dir.join("b"));
    for file in [&a, &b] {
        std::fs::write(file, "value\n").unwrap();
    }
    let process = |parent, path| cjin_tracer::Process {
        parent, paths: [(path, cjin_rows::WT)].into(), ..Default::default()
    };
    let fake = tracer_fake::Fake::new([Traced {
        processes: [(1, process(0, a.clone())), (2, process(1, b.clone()))].into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "read x < a; bash -c 'read y < b'; echo done".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
        let child = run.processes.values().find(|p| p.paths.contains_key(&b)).unwrap();
        let parent = &run.processes[&child.parent];
        assert!(parent.paths.contains_key(&a) && !parent.paths.contains_key(&b));
    }
}

#[cfg(unix)]
#[test]
fn a_refused_read_is_still_a_read() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let path = dir.join("denied");
    std::fs::write(&path, "value\n").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(std::fs::File::open(&path).is_err());
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), reads: [path.clone()].into(), ..Default::default()
    }]);
    let mut runs = Vec::new();
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "{ read -r v < denied; } 2>/dev/null; true".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        runs.push(tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools));
    }
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    for run in runs {
        assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
        assert!(run.unseen.is_empty(), "{:?}", run.unseen);
        assert!(run.reads.contains(&path), "{:?}", run.reads);
    }
}

#[cfg(unix)]
#[test]
fn removes_and_renames_are_recorded_on_unix() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let removed = dir.join("removed");
    let from = dir.join("from");
    let to = dir.join("to");
    std::fs::write(&removed, "remove").unwrap();
    std::fs::write(&from, "rename").unwrap();
    #[cfg(target_os = "macos")]
    for name in ["rm", "mv"] {
        let copy = dir.join(name);
        std::fs::copy(Path::new("/bin").join(name), &copy).unwrap();
        assert!(std::process::Command::new("/usr/bin/codesign").args(["-f", "-s", "-"]).arg(copy).status().unwrap().success());
    }
    let script = if cfg!(target_os = "macos") { "./rm removed && ./mv from to" } else { "rm removed && mv from to" };
    let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
    let run = Procio.trace(OsStr::new("bash"), &["-c".into(), script.into()], &dir, &[], &[], Duration::from_secs(30), tools);
    assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    assert!(run.removed.contains(&removed), "{:?}", run.removed);
    assert_eq!(run.renamed.get(&to), Some(&from));
    assert!(run.processes.values().any(|p| p.removed.contains(&removed)));
    assert!(run.processes.values().any(|p| p.renamed.get(&to) == Some(&from)));
    assert!(!run.unresolved_removed.contains(&removed));
    assert!(!run.unresolved_rename_from.contains(&from));
    assert!(!run.unresolved_rename_to.contains(&to));
    for process in run.processes.values() {
        assert!(!process.unresolved_removed.contains(&removed));
        assert!(!process.unresolved_rename_from.contains(&from));
        assert!(!process.unresolved_rename_to.contains(&to));
    }
}

#[cfg(unix)]
#[test]
fn writes_land_only_on_the_writing_process() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let a = dir.join("a");
    let out = dir.join("out");
    std::fs::write(&a, "value\n").unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0),
        processes: [
            (1, cjin_tracer::Process { parent: 0, paths: [(a.clone(), cjin_rows::WT)].into(), ..Default::default() }),
            (2, cjin_tracer::Process {
                parent: 1, paths: [(out.clone(), cjin_rows::WT)].into(), writes: [out.clone()].into(),
                ..Default::default()
            }),
        ].into(),
        ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "read x < a; bash -c 'echo v > out'; true".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{} {}", run.why, run.output);
        assert!(run.unseen.is_empty(), "{:?}", run.unseen);
        let writers: Vec<_> = run.processes.values().filter(|process| process.writes.contains(&out)).collect();
        assert_eq!(writers.len(), 1);
        let parent = &run.processes[&writers[0].parent];
        assert!(parent.paths.contains_key(&a));
        assert!(!parent.writes.contains(&out));
    }
}

#[cfg(unix)]
#[test]
fn only_successful_exclusive_creation_is_scratch() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let new = dir.join("new");
    let old = dir.join("old");
    std::fs::write(&old, "before").unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), created: [new.clone()].into(), writes: [new.clone()].into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), "set -C; echo data > new && ! echo data > old".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, &dir, &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{}", run.output);
        assert!(run.created.contains(&new), "{:?}", run.created);
        assert!(run.writes.contains(&new));
        assert!(!run.writes.contains(&old) && !run.created.contains(&old));
    }
}

#[cfg(unix)]
#[test]
fn the_tmpdir_a_run_sees_is_its_own_realpath() {
    let tmp = tempfile::tempdir().unwrap();
    let fake = tracer_fake::Fake::new([Traced {
        code: Some(0), output: "/scratch/t\n/scratch/t\n".into(), ..Default::default()
    }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), r#"printf '%s\n' "$TMPDIR" && cd "$TMPDIR" && pwd -P"#.into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.code, Some(0), "{}", run.output);
        let lines: Vec<_> = run.output.lines().collect();
        assert_eq!(lines.len(), 2, "{}", run.output);
        assert!(!lines[0].is_empty(), "{}", run.output);
        assert_eq!(lines[0], lines[1], "{}", run.output);
    }
}

#[cfg(unix)]
#[test]
fn invalid_bytes_do_not_erase_a_child_error() {
    let tmp = tempfile::tempdir().unwrap();
    let output = "�child.py:3: RuntimeError";
    let fake = tracer_fake::Fake::new([Traced { output: output.into(), ..Default::default() }]);
    for tracer in [&fake as &dyn Tracer, &Procio] {
        let args = ["-c".into(), r"printf '\377child.py:3: RuntimeError' >&2".into()];
        let tools = cfg!(target_os = "macos").then(|| Path::new("/opt/homebrew/bin"));
        let run = tracer.trace(OsStr::new("bash"), &args, tmp.path(), &[], &[], Duration::from_secs(5), tools);
        assert_eq!(run.output, output);
    }
}
