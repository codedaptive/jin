// codechi:test zit
use super::*;
use cjin_cases::ToolFault;

fn tracked_lock(message: &str) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample")).unwrap();
    fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    let lock = top.join("sample/Cargo.lock");
    let absent = message.contains("cannot create");
    if !absent { fs::write(&lock, "original lock\n").unwrap(); }
    script(&top.join("rustc"), "echo 'host: test-target'");
    let error = message.replace("<LOCK>", lock.to_str().unwrap());
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\ncase \" $* \" in *' --locked '*) echo '{error}' >&2; exit 101 ;; esac\necho '{{\"packages\":[],\"workspace_members\":[]}}'"));
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec![".".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracer = tracer_fake::Fake::new([]);
    let tracked = ["sample/Cargo.lock".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None };
    let result = Cargo::new(ctx).workspace_meta("sample", None);
    assert!(result.is_err(), "tracked stale lock was accepted: {result:?}");
    let text = result.unwrap_err();
    let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
    assert_eq!(ToolFault::from_text(&text), Some(ToolFault::new("lock-stale", &slower)), "{text}");
    assert_eq!(text.lines().last(), Some(format!("tool fault: lock-stale; slower path: {slower}").as_str()));
    assert!(text.contains(lock.to_str().unwrap()), "{text}");
    assert_eq!(fs::read(&lock).ok().as_deref(), if absent { None } else { Some(b"original lock\n".as_slice()) });
}

macro_rules! stale_cases {
    ($($name:ident: $message:expr),+ $(,)?) => { $(#[test] fn $name() { tracked_lock($message); })+ };
}

stale_cases! {
    cannot_update: "error: cannot update the lock file <LOCK> because --locked was passed to prevent this",
    cannot_create: "error: cannot create the lock file <LOCK> because --locked was passed to prevent this",
    needs_update: "error: the lock file <LOCK> needs to be updated but --locked was passed to prevent this",
}

#[test]
fn tracked_lock_is_passed_to_each_cargo_call() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let manifest = top.join("sample/Cargo.toml");
    fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("sample/Cargo.lock"), "lock\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), "source").unwrap();
    let binary = top.join("suite");
    let target = json!({"name":"sample", "kind":["lib"]});
    let meta = json!({"target_directory":top.join("target"), "workspace_members":["sample"], "packages":[
        {"id":"sample", "name":"sample", "manifest_path":manifest, "targets":[target]}],
        "resolve":{"nodes":[{"id":"sample", "deps":[]}]}});
    let artifact = json!({"reason":"compiler-artifact", "profile":{"test":true},
        "manifest_path":manifest, "target":target, "executable":binary});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\necho '{meta}'"));
    script(&binary, "case \"$*\" in '--list --format terse') echo 'one: test' ;; '--list --ignored --format terse') : ;; *) exit 1 ;; esac");
    fs::write(binary.with_extension("d"), "suite: sample/src/lib.rs\n").unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let tracer = tracer_fake::Fake::new([
        cjin_tracer::Traced { code: Some(0), output: artifact.to_string(), ..Default::default() },
        cjin_tracer::Traced { code: Some(0), output: "src/lib.rs - (line 1): test\n".into(), ..Default::default() },
    ]);
    let tracked = ["sample/Cargo.lock".into(), "sample/src/lib.rs".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx);
    runner.prebuild_cargo(&["sample".into()], Instant::now() + Duration::from_secs(3600));
    let result = runner.list(&crate::listing_call(&config.runners[0], "sample"));
    assert!(result.is_ok(), "{:?}", result.as_ref().err());
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    let traced = tracer.calls.lock().unwrap();
    let mut all: Vec<String> = calls.lines().map(String::from).collect();
    all.extend(traced.iter().map(|call| call.args.join(" ")));
    for verb in ["metadata --format-version", "build --profile test", "test --doc"] {
        assert!(all.iter().any(|line| line.starts_with(verb)), "{verb}: {all:?}");
    }
    assert!(calls.lines().all(|line| line.split_whitespace().any(|arg| arg == "--locked")), "{calls}");
    assert!(traced.iter().all(|call| call.args.iter().any(|arg| arg == "--locked")), "{traced:?}");
}

#[test]
fn untracked_lock_written_once_is_noted_once_across_runs() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let manifest = top.join("sample/Cargo.toml");
    fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), "source").unwrap();
    let binary = top.join("suite");
    let target = json!({"name":"sample", "kind":["lib"]});
    let meta = json!({"target_directory":top.join("target"), "workspace_members":["sample"], "packages":[
        {"id":"sample", "name":"sample", "manifest_path":manifest, "targets":[target]}],
        "resolve":{"nodes":[{"id":"sample", "deps":[]}]}});
    let artifact = json!({"reason":"compiler-artifact", "profile":{"test":true},
        "manifest_path":manifest, "target":target, "executable":binary});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\nprintf 'generated' > sample/Cargo.lock\ncase \"$1\" in\n  metadata) echo '{meta}' ;;\n  build) echo '{artifact}' ;;\nesac"));
    script(&binary, ":");
    fs::write(binary.with_extension("d"), "suite: sample/src/lib.rs\n").unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let passed = cjin_tracer::Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(), ..Default::default() };
    let tracer = tracer_fake::Fake::new([passed.clone(), passed]);
    let tracked = ["sample/src/lib.rs".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx);
    let case = TestCase::parse("r:sample/unit/sample::one", &config.runners[0]).unwrap();
    for _ in 0..2 {
        let result = runner.run(&case).unwrap();
        assert_eq!(result.outcome, "pass");
    }
    let notes = runner.notes();
    assert_eq!(notes.iter().filter(|note| note.contains("sample/Cargo.lock") && note.contains("wrote")).count(), 1, "{notes:?}");
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    assert!(calls.lines().all(|line| !line.split_whitespace().any(|arg| arg == "--locked")), "{calls}");
    let traced = tracer.calls.lock().unwrap();
    assert!(traced.iter().filter(|call| call.program == top.join("cargo").to_string_lossy())
        .all(|call| !call.args.iter().any(|arg| arg == "--locked")), "{traced:?}");
}

#[test]
fn untracked_lock_on_disk_is_noted_once_across_runs() {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let manifest = top.join("sample/Cargo.toml");
    fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    let lock = top.join("sample/Cargo.lock");
    fs::write(&lock, "kept lock\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), "source").unwrap();
    let binary = top.join("suite");
    let target = json!({"name":"sample", "kind":["lib"]});
    let meta = json!({"target_directory":top.join("target"), "workspace_members":["sample"], "packages":[
        {"id":"sample", "name":"sample", "manifest_path":manifest, "targets":[target]}],
        "resolve":{"nodes":[{"id":"sample", "deps":[]}]}});
    let artifact = json!({"reason":"compiler-artifact", "profile":{"test":true},
        "manifest_path":manifest, "target":target, "executable":binary});
    script(&top.join("rustc"), "echo 'host: test-target'");
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\ncase \"$1\" in\n  metadata) echo '{meta}' ;;\n  build) echo '{artifact}' ;;\nesac"));
    script(&binary, ":");
    fs::write(binary.with_extension("d"), "suite: sample/src/lib.rs\n").unwrap();
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top);
    let passed = cjin_tracer::Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(), ..Default::default() };
    let tracer = tracer_fake::Fake::new([passed.clone(), passed]);
    let tracked = ["sample/src/lib.rs".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None };
    let runner = Cargo::new(ctx);
    let case = TestCase::parse("r:sample/unit/sample::one", &config.runners[0]).unwrap();
    for _ in 0..2 {
        assert_eq!(runner.run(&case).unwrap().outcome, "pass");
    }
    let notes = runner.notes();
    assert_eq!(notes.iter().filter(|note| note.contains("git does not track sample/Cargo.lock")).count(), 1, "{notes:?}");
    assert!(!notes.iter().any(|note| note.contains("wrote")), "{notes:?}");
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    assert!(calls.lines().all(|line| !line.split_whitespace().any(|arg| arg == "--locked")), "{calls}");
    let traced = tracer.calls.lock().unwrap();
    assert!(traced.iter().filter(|call| call.program == top.join("cargo").to_string_lossy())
        .all(|call| !call.args.iter().any(|arg| arg == "--locked")), "{traced:?}");
    assert_eq!(fs::read(&lock).unwrap(), b"kept lock\n");
}
