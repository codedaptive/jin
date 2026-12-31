// codechi:test zit
#![cfg(unix)]

#[path = "commands/command_fixture.rs"]
mod command_fixture;

mod lock_stale {
use super::command_fixture::{fixture, script};
use cjin_cases::{JinConfig, RunnerConfig, TestCase, ToolFault};
use serde_json::json;
use cjin_evaluator::Evaluator;
use cjin_execution::Execution;
use cjin_runner::{ListingError, Runner};
use cjin_runner_cargo::Cargo;
use std::fs;

macro_rules! packages_locked_rows {
    ($($name:ident: $present:expr),+ $(,)?) => {
        $(#[test] fn $name() {
            let Some(dir) = fixture() else { return };
            let top = dir.join("work");
            fs::create_dir_all(top.join("sample")).unwrap();
            assert!(std::process::Command::new("/usr/bin/git").args(["init", "-q"]).current_dir(&top).status().unwrap().success());
            let manifest = top.join("sample/Cargo.toml");
            let lock = top.join("sample/Cargo.lock");
            fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
            if $present { fs::write(&lock, b"original lock\n").unwrap(); }
            let meta = json!({"workspace_root": top, "packages": [{"name": "sample", "manifest_path": manifest, "dependencies": []}]});
            script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
manifest=''
previous=''
locked=false
for arg in "$@"; do
    if [ "$previous" = '--manifest-path' ]; then manifest="$arg"; fi
    if [ "$arg" = '--locked' ]; then locked=true; fi
    previous="$arg"
done
if [ "$locked" = false ]; then printf 'rewritten\n' > "${{manifest%/*}}/Cargo.lock"; fi
echo '{meta}'"#));
            tracer_fake::settle(&dir, None);
            assert_eq!(cjin_runner_cargo::packages(&top, &["sample".into()]).unwrap(),
                vec![("sample".to_string(), "sample".to_string(), Vec::<String>::new())]);
            let calls = fs::read_to_string(top.join("calls")).unwrap();
            let metadata: Vec<_> = calls.lines().filter(|line| line.split_whitespace().next() == Some("metadata")).collect();
            assert!(!metadata.is_empty(), "{calls}");
            assert!(metadata.iter().all(|line| line.split_whitespace().any(|arg| arg == "--locked")), "{calls}");
            assert_eq!(fs::read(&lock).ok().as_deref(), if $present { Some(b"original lock\n".as_slice()) } else { None });
        })+
    };
}

packages_locked_rows! {
    packages_locked_with_untracked_lock: true,
    packages_locked_without_lock: false,
}

fn refusal(message: &str, absent: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample")).unwrap();
    fs::write(top.join("sample/Cargo.toml"), "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    let lock = top.join("sample/Cargo.lock");
    if !absent { fs::write(&lock, b"original lock\n").unwrap(); }
    script(&top.join("rustc"), "echo 'host: test-target'");
    let error = message.replace("<LOCK>", lock.to_str().unwrap());
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\ncase \" $* \" in *' --no-deps '*) ;; *' --locked '*) echo '{error}' >&2; exit 101 ;; esac\necho '{{\"packages\":[],\"workspace_members\":[]}}'"));
    tracer_fake::settle(&dir, None);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let tracked = ["sample/Cargo.lock".into()].into();
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &cjin_tracer_procio::Procio, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let result = Cargo::new(ctx).list(&config.runners[0], "sample");
    let (text, met) = match result {
        Err(ListingError::Pending { message, faults, stop: None, unkept: None, .. }) => {
            let [met]: [_; 1] = faults.try_into().unwrap();
            (message, met)
        }
        Err(other) => panic!("expected a pending refusal: {other:?}"),
        Ok(_) => panic!("tracked lock did not cause a pending refusal"),
    };
    let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
    assert_eq!((&text, &met.fault), (&met.cause, &ToolFault::new("lock-stale", &slower)), "{text}");
    assert!(text.contains(lock.to_str().unwrap()), "{text}");
    assert_eq!(fs::read(&lock).ok().as_deref(), if absent { None } else { Some(b"original lock\n".as_slice()) });
}

macro_rules! refusal_rows {
    ($($name:ident: ($message:expr, $absent:expr)),+ $(,)?) => {
        $(#[test] fn $name() { refusal($message, $absent); })+
    };
}

refusal_rows! {
    cannot_update: ("error: cannot update the lock file <LOCK> because --locked was passed to prevent this", false),
    cannot_create: ("error: cannot create the lock file <LOCK> because --locked was passed to prevent this", true),
    needs_update: ("error: the lock file <LOCK> needs to be updated but --locked was passed to prevent this", false),
}

fn lock_flow(tracked_lock: bool, present: bool, traced_build: bool, refuse_build: bool) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    fs::create_dir_all(top.join("sample/src")).unwrap();
    fs::create_dir_all(top.join("target")).unwrap();
    let manifest = top.join("sample/Cargo.toml");
    let lock = top.join("sample/Cargo.lock");
    fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
    fs::write(top.join("sample/src/lib.rs"), "source").unwrap();
    if present { fs::write(&lock, b"original lock\n").unwrap(); }
    let binary = top.join("suite");
    let target = json!({"name":"sample", "kind":["lib"], "src_path":top.join("sample/src/lib.rs")});
    let meta = json!({"target_directory":top.join("target"), "workspace_members":["sample"], "packages":[
        {"id":"sample", "name":"sample", "manifest_path":manifest, "targets":[target]}],
        "resolve":{"nodes":[{"id":"sample", "deps":[]}]}});
    let artifact = json!({"reason":"compiler-artifact", "package_id":"sample", "profile":{"test":true},
        "manifest_path":manifest, "target":target, "executable":binary});
    script(&top.join("rustc"), "echo 'host: test-target'");
    let build = if refuse_build {
        format!("echo 'error: the lock file {} needs to be updated but --locked was passed to prevent this' >&2; exit 101", lock.display())
    } else {
        format!("echo '{artifact}'")
    };
    script(&top.join("cargo"), &format!("echo \"$*\" >> calls\ncase \"$1\" in metadata) echo '{meta}' ;; build) {build} ;; test) : ;; esac"));
    tracer_fake::settle(&top, None);
    script(&binary, "case \"$*\" in '--list --format terse') echo 'one: test' ;; '--list --ignored --format terse') : ;; *) echo 'test one ... ok'; echo 'test result: ok. 1 passed; 0 failed' ;; esac");
    fs::write(binary.with_extension("d"), format!("suite: {}\n", top.join("sample/src/lib.rs").display())).unwrap();
    fs::write(top.join("calls"), "").unwrap();
    tracer_fake::settle(&dir, None);
    let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
    let evaluator = Evaluator::new(&top).set_up().unwrap();
    let tracer = tracer_fake::Fake::new([cjin_tracer::Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(), ..Default::default() }]);
    let mut tracked = ["sample/Cargo.toml".into(), "sample/src/lib.rs".into()].into_iter().collect::<std::collections::BTreeSet<String>>();
    if tracked_lock { tracked.insert("sample/Cargo.lock".into()); }
    let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: if traced_build { &cjin_tracer_procio::Procio } else { &tracer }, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let store = store_memory::Memory::default();
    if traced_build && !refuse_build {
        use cjin_store::BuildReads;
        let key = format!("{}linked-unit:{}", cjin_store::CARGO_EVIDENCE, artifact.to_string().replace(top.to_str().unwrap(), "$TOP"));
        let hash = cjin_rows::blob_id(&fs::read(&binary).unwrap());
        store.save_build_reads(&key, &hash, &[cjin_rows::Row::new(cjin_rows::WT, "missing", cjin_rows::ABSENT)]).unwrap();
    }
    let runner = Cargo::new(ctx);
    let runner = if traced_build { runner.with_build_reads(&store) } else { runner };
    if refuse_build {
        let result = runner.list(&config.runners[0], "sample");
        let (text, met) = match result {
            Err(ListingError::Pending { message, faults, stop: None, unkept: None, .. }) => {
                let [met]: [_; 1] = faults.try_into().unwrap();
                (message, met)
            }
            Err(other) => panic!("expected a pending lock refusal: {other:?}"),
            Ok(_) => panic!("expected a pending lock refusal, got a listing"),
        };
        let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
        assert_eq!((&text, &met.fault), (&met.cause, &ToolFault::new("lock-stale", &slower)), "{text}");
        let calls = fs::read_to_string(top.join("calls")).unwrap();
        assert!(calls.lines().any(|line| line.split_whitespace().next() == Some("build") && line.split_whitespace().any(|arg| arg == "--locked")), "{calls}");
        assert_eq!(fs::read(&lock).unwrap(), b"original lock\n");
        return;
    }
    let listed = runner.list(&config.runners[0], "sample").unwrap();
    assert!(listed.tests.contains(&"r:sample/unit/sample::one".to_string()), "{:?}", listed.tests);
    let case = TestCase::parse("r:sample/unit/sample::one", &config.runners[0]).unwrap();
    assert_eq!(runner.run(&case).unwrap().outcome, "pass");
    let calls = fs::read_to_string(top.join("calls")).unwrap();
    for verb in ["metadata", "build", "test"] {
        assert!(calls.lines().any(|line| line.split_whitespace().next() == Some(verb)), "{calls}");
    }
    assert!(calls.lines().filter(|line| !line.split_whitespace().any(|arg| arg == "--no-deps")).all(|line| line.split_whitespace().take_while(|arg| *arg != "--").any(|arg| arg == "--locked") == tracked_lock), "{calls}");
    assert!(!runner.notes().iter().any(|note| note.contains("lock-stale")));
    assert_eq!(fs::read(&lock).ok().as_deref(), if present { Some(b"original lock\n".as_slice()) } else { None });
}

macro_rules! lock_rows {
    ($($name:ident: ($tracked:expr, $present:expr, $traced:expr, $refuse:expr)),+ $(,)?) => {
        $(#[test] fn $name() { lock_flow($tracked, $present, $traced, $refuse); })+
    };
}

lock_rows! {
    tracked_lock_normal: (true, true, false, false),
    untracked_lock_present: (false, true, false, false),
    untracked_lock_absent: (false, false, false, false),
    tracked_lock_traced: (true, true, true, false),
    untracked_lock_traced: (false, true, true, false),
    traced_build_refuses_stale_lock: (true, true, true, true),
}
}

mod clean_tracked_lock {
    use super::command_fixture::{fixture, script};
    use cjin_cases::{JinConfig, RunnerConfig, ToolFault};
    use cjin_evaluator::Evaluator;
    use cjin_execution::Execution;
    use cjin_runner::{ListingError, Runner};
    use cjin_runner_cargo::Cargo;
    use serde_json::json;
    use std::fs;

    fn clean(refuse: bool) {
        let Some(dir) = fixture() else { return };
        let top = dir.join("work");
        fs::create_dir_all(top.join("sample/src")).unwrap();
        fs::create_dir_all(top.join("target")).unwrap();
        let manifest = top.join("sample/Cargo.toml");
        let lock = top.join("sample/Cargo.lock");
        fs::write(&manifest, "[package]\nname='sample'\nversion='0.1.0'\n").unwrap();
        fs::write(&lock, b"original lock\n").unwrap();
        fs::write(top.join("sample/src/lib.rs"), "source").unwrap();
        let binary = top.join("target/suite");
        script(&binary, "case \"$*\" in '--list --format terse') echo 'one: test' ;; *) : ;; esac");
        let target = json!({"name":"sample", "kind":["lib"], "src_path":top.join("sample/src/lib.rs")});
        let meta = json!({"target_directory":top.join("target"), "workspace_members":["sample"], "packages":[
            {"id":"sample", "name":"sample", "manifest_path":manifest, "targets":[target]}],
            "resolve":{"nodes":[{"id":"sample", "deps":[]}]}});
        let artifact = json!({"reason":"compiler-artifact", "package_id":"sample", "profile":{"test":true},
            "manifest_path":manifest, "target":target, "executable":binary});
        let action = if refuse {
            format!("echo 'error: the lock file {} needs to be updated but --locked was passed to prevent this' >&2; exit 101", lock.display())
        } else {
            format!("echo 'suite: {}' > '{}'", top.join("sample/src/lib.rs").display(), binary.with_extension("d").display())
        };
        script(&top.join("rustc"), "echo 'host: test-target'");
        script(&top.join("cargo"), &format!("echo \"$*\" >> calls\ncase \"$1\" in metadata) echo '{meta}' ;; build) echo '{artifact}' ;; clean) {action} ;; test) : ;; esac"));
        fs::write(top.join("calls"), "").unwrap();
        tracer_fake::settle(&dir, None);
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["sample".into()], program: None }], ..Default::default() };
        let evaluator = Evaluator::new(&top).set_up().unwrap();
        let tracked = ["sample/Cargo.toml", "sample/Cargo.lock", "sample/src/lib.rs"].map(String::from).into();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &cjin_tracer_procio::Procio, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let result = Cargo::new(ctx).list(&config.runners[0], "sample");
        let calls = fs::read_to_string(top.join("calls")).unwrap();
        let clean: Vec<_> = calls.lines().filter(|line| line.split_whitespace().next() == Some("clean")).collect();
        assert_eq!(clean.len(), 1, "{calls}");
        assert!(clean[0].split_whitespace().any(|arg| arg == "--locked"), "{calls}");
        if refuse {
            let (text, met) = match result {
                Err(ListingError::Pending { message, faults, stop: None, unkept: None, .. }) => {
                    let [met]: [_; 1] = faults.try_into().unwrap();
                    (message, met)
                }
                Err(other) => panic!("expected a pending lock refusal: {other:?}"),
                Ok(_) => panic!("expected a pending lock refusal, got a listing"),
            };
            let slower = format!("cargo update --workspace --manifest-path {}/Cargo.toml, then commit {}/Cargo.lock, then the same command", top.join("sample").display(), top.join("sample").display());
            assert_eq!((&text, &met.fault), (&met.cause, &ToolFault::new("lock-stale", &slower)), "{text}");
        } else {
            assert!(matches!(result, Ok(found) if found.tests.contains(&"r:sample/unit/sample::one".to_string())));
        }
        assert_eq!(fs::read(&lock).unwrap(), b"original lock\n");
    }

    macro_rules! rows {
        ($($name:ident: $refuse:expr),+ $(,)?) => { $(#[test] fn $name() { clean($refuse); })+ };
    }

    rows! {
        clean_passes_locked: false,
        clean_refusal_is_lock_stale: true,
    }
}

mod listed_root_manifest {
    use super::command_fixture::{fixture, script};
    use cjin_cases::{JinConfig, RunnerConfig};
    use cjin_evaluator::Evaluator;
    use cjin_execution::Execution;
    use cjin_runner_cargo::Cargo;
    use serde_json::json;
    use std::fs;

    #[test]
    fn missing_listed_root_probes_ancestor_without_writing_lock() {
        let Some(dir) = fixture() else { return };
        let top = dir.join("work");
        fs::create_dir_all(top.join("a/sub")).unwrap();
        fs::write(top.join("a/Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        script(&top.join("cargo"), &format!(r#"echo "$PWD|$*" >> '{}/calls'
case " $* " in *' --locked '*) ;; *) printf 'generated' > '{}/a/Cargo.lock' ;; esac
echo '{{"workspace_root":"{}","packages":[]}}'"#, top.display(), top.display(), top.join("a").display()));
        tracer_fake::settle(&dir, None);
        let result = cjin_runner_cargo::package_roots(&top, &["a/sub".into()]);
        let Err(cjin_runner::RunFault::Failed(error)) = result else { panic!("{result:?}") };
        assert_eq!(cjin_cases::ToolFault::from_text(&error).map(|fault| fault.reason), Some("no-package".into()), "{error}");
        let calls = fs::read_to_string(top.join("calls")).unwrap_or_default();
        assert!(calls.starts_with(&format!("{}|metadata ", top.join("a/sub").display())), "{calls}");
        assert!(!calls.contains("--manifest-path"), "{calls}");
        assert!(calls.split_whitespace().any(|arg| arg == "--locked"), "{calls}");
        assert!(!top.join("a/Cargo.lock").exists());
    }

    #[test]
    fn prebuild_uses_listed_root_not_ancestor_workspace() {
        let Some(dir) = fixture() else { return };
        let top = dir.join("work");
        fs::create_dir_all(top.join("a/src")).unwrap();
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers = []\n").unwrap();
        fs::write(top.join("a/Cargo.toml"), "[package]\nname = 'a'\nversion = '0.1.0'\n[workspace]\n").unwrap();
        fs::write(top.join("a/src/lib.rs"), "#[test] fn one() {}\n").unwrap();
        let metadata = json!({"workspace_root":top.join("a"), "target_directory":top.join("target"),
            "workspace_members":["a"], "packages":[{"id":"a", "name":"a",
            "manifest_path":top.join("a/Cargo.toml"), "targets":[]}], "resolve":{"nodes":[]}});
        script(&top.join("rustc"), "echo 'host: test-target'");
        script(&top.join("cargo"), &format!(r#"echo "$*" >> calls
manifest=''
previous=''
for arg in "$@"; do
    if [[ "$previous" == --manifest-path ]]; then manifest="$arg"; fi
    previous="$arg"
done
case " $* " in *' --locked '*) ;; *) if [[ -n "$manifest" ]]; then printf 'generated' > "${{manifest%/*}}/Cargo.lock"; fi ;; esac
echo '{metadata}'"#));
        tracer_fake::settle(&dir, None);
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None }], ..Default::default() };
        let evaluator = Evaluator::new(&top).set_up().unwrap();
        let tracer = tracer_fake::Fake::new([]);
        let tracked = ["a/Cargo.toml".into(), "a/src/lib.rs".into()].into();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        Cargo::new(ctx).prebuild_cargo(&["a".into()]);
        let mut calls: Vec<String> = fs::read_to_string(top.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect();
        calls.extend(tracer.calls.lock().unwrap().iter().filter(|call| call.program == top.join("cargo").as_os_str()).map(|call| call.args.join(" ")));
        assert!(!calls.is_empty());
        assert!(calls.iter().all(|line| !line.contains(&format!("--manifest-path {}", top.join("Cargo.toml").display()))), "{calls:?}");
        assert!(!top.join("Cargo.lock").exists());
    }
}

mod prebuild_not_in_root {
    use super::command_fixture::{cached, fixture, script, template, BuildTracer};
    use cjin_cases::{JinConfig, RunnerConfig, TestCase};
    use cjin_evaluator::Evaluator;
    use cjin_execution::Execution;
    use cjin_rows::WT;
    use cjin_runner::Runner;
    use cjin_runner_cargo::Cargo;
    use cjin_store::BuildReads;
    use cjin_tracer::Traced;
    use serde_json::json;
    use std::fs;
    use store_memory::Memory;

    fn owner(row: u8) {
        let Some(dir) = fixture() else { return };
        let top = dir.join("work");
        for root in ["sample", "b", "a", "sample/slow"] {
            fs::create_dir_all(top.join(root)).unwrap();
            fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname='{}'\nversion='0.1.0'\n", root.replace('/', "-"))).unwrap();
            fs::write(top.join(root).join("main.rs"), "source").unwrap();
        }
        fs::write(top.join("hidden"), "tracked but unread").unwrap();
        tracer_fake::settle(&dir, None);
        let sample_target = template(&dir,"sample");
        let owner_target = template(&dir,if row == 1 || row == 5 { "sample" } else { "b" });
        fs::create_dir_all(sample_target.join("debug")).unwrap();
        fs::create_dir_all(owner_target.join("debug")).unwrap();
        let suite = sample_target.join("debug/suite-sample");
        let tool = owner_target.join("debug/toolbin");
        fs::write(&suite, "built").unwrap();
        fs::write(&tool, "built").unwrap();
        fs::write(suite.with_extension("d"), "suite-sample: main.rs\n").unwrap();
        fs::write(tool.with_extension("d"), "toolbin: main.rs\n").unwrap();
        let harness = json!({"name":"suite", "kind":["test"], "src_path":top.join("sample/main.rs")});
        let program = json!({"name":"toolbin", "kind":["bin"], "src_path":top.join("sample/slow/main.rs")});
        let sample = json!({"id":"sample-id", "name":"sample", "manifest_path":top.join("sample/Cargo.toml"), "targets":[harness]});
        let b = json!({"id":"b-id", "name":"b", "manifest_path":top.join("b/Cargo.toml"), "targets":[]});
        let owner = json!({"id":"tool-id", "name":"tool", "manifest_path":top.join("sample/slow/Cargo.toml"), "targets":[program]});
        let metadata = |member: &str, packages: Vec<serde_json::Value>| {
            let holds_tool = packages.iter().any(|package| package["id"] == "tool-id") && member != "tool-id";
            let deps = if holds_tool { vec![json!({"name":"tool", "pkg":"tool-id", "dep_kinds":[{"kind":null,"target":null}]})] } else { vec![] };
            json!({"target_directory":top.join("target"), "workspace_members":[member], "packages":packages,
                "resolve":{"nodes":[{"id":member,"deps":deps},{"id":"tool-id","deps":[]}]}})
        };
        let sample_meta = metadata("sample-id", if row == 1 || row == 5 { vec![sample.clone(), owner.clone()] } else { vec![sample.clone()] });
        let b_meta = metadata("b-id", if matches!(row, 2 | 4) { vec![b.clone(), owner.clone()] } else { vec![b.clone()] });
        let owner_meta = metadata("tool-id", vec![owner]);
        script(&top.join("rustc"), "echo 'host: test-target'");
        script(&top.join("cargo"), &format!(r#"echo "$*" >> '{calls}'
manifest=''
previous=''
for arg in "$@"; do
    if [[ "$previous" == --manifest-path ]]; then manifest="$arg"; fi
    previous="$arg"
done
case " $* " in *' --locked '*) ;; *) if [[ -n "$manifest" ]]; then printf 'generated' > "${{manifest%/*}}/Cargo.lock"; fi ;; esac
case "$*" in
  *"{}/sample/slow/Cargo.toml"*) echo '{owner_meta}' ;;
  *"{}/sample/Cargo.toml"*) echo '{sample_meta}' ;;
  *"{}/b/Cargo.toml"*) echo '{b_meta}' ;;
  *) exit 1 ;;
esac"#, top.display(), top.display(), top.display(), calls = dir.join("calls").display()));
        tracer_fake::settle(&dir, None);
        let test_artifact = json!({"reason":"compiler-artifact", "package_id":"sample-id", "profile":{"test":true},
            "manifest_path":top.join("sample/Cargo.toml"), "target":harness, "executable":suite});
        let tool_artifact = json!({"reason":"compiler-artifact", "package_id":"tool-id", "profile":{"test":false},
            "manifest_path":top.join("sample/slow/Cargo.toml"), "target":program, "executable":tool, "filenames":[tool]});
        let first = Traced { code: Some(0), output: test_artifact.to_string(), ..Default::default() };
        let second = Traced { code: Some(0), output: tool_artifact.to_string(), ..Default::default() };
        let pass = Traced { code: Some(0), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed\n".into(),
            reads: [tool.clone()].into(), ..Default::default() };
        let roots = match row {
            1 | 5 => vec!["sample".into()],
            4 => vec!["a".into(), "b".into(), "sample".into()],
            _ => vec!["sample".into(), "b".into()],
        };
        let config = JinConfig { runners: vec![RunnerConfig { name: "r".into(), kind: "cargo".into(), roots, program: None }], ..Default::default() };
        let evaluator = Evaluator::new(&top).set_up().unwrap();
        let store = Memory::default();
        store.learn_program("r:sample/test/suite::one", "sample/slow/bin/toolbin").unwrap();
        let replies = cached(&store, &first, &second, |_| {
            if row == 3 { vec![first.clone(), pass.clone()] } else { vec![first.clone(), second.clone(), pass.clone()] }
        });
        let tracer = BuildTracer::new(replies);
        let tracked = ["sample/Cargo.toml", "sample/main.rs", "b/Cargo.toml", "b/main.rs", "sample/slow/Cargo.toml", "sample/slow/main.rs", "hidden"].map(String::from).into();
        let ctx = Execution { config: &config, evaluator: &evaluator, state: &dir, tracer: &tracer, tracked: &tracked, events: None, tools: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
        let runner = Cargo::new(ctx).with_build_reads(&store);
        let case = TestCase::parse("r:sample/test/suite::one", &config.runners[0]).unwrap();
        runner.prebuild_selected(&[(case.clone(), Vec::new())], 1).unwrap();
        let mut calls: Vec<String> = fs::read_to_string(dir.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect();
        calls.extend(tracer.fake.calls.lock().unwrap().iter().filter(|call| call.program == top.join("cargo").as_os_str()).map(|call| call.args.join(" ")));
        let forbidden = format!("--manifest-path {}", top.join("sample/slow/Cargo.toml").display());
        assert!(calls.iter().all(|line| !line.contains(&forbidden)), "{calls:?}");
        assert!(!top.join("sample/slow/Cargo.lock").exists());
        if row == 3 {
            assert!(calls.iter().all(|line| !line.contains("tool-id")), "{calls:?}");
            tracer_fake::settle(&dir, None);
            let run = runner.run(&case).unwrap();
            assert_eq!(run.outcome, "pass");
            let later = fs::read_to_string(dir.join("calls")).unwrap_or_default();
            let traced = tracer.fake.calls.lock().unwrap();
            assert!(later.lines().chain(traced.iter().filter(|call| call.program == top.join("cargo").as_os_str())
                .map(|call| call.args.join(" ")).collect::<Vec<_>>().iter().map(String::as_str))
                .all(|line| !line.contains(&forbidden) && !line.contains("tool-id")), "{later}\n{traced:?}");
            assert!(!top.join("sample/slow/Cargo.lock").exists());
            let notes = runner.notes();
            assert_eq!(notes.iter().filter(|line| line.starts_with("sample/slow:") && line.contains("inputs not known")).count(), 1, "{notes:?}");
            for file in &tracked {
                assert!(run.rows.iter().chain(run.group.iter().flat_map(|group| group.2.iter())).any(|r| r.kind == WT && &r.name == file), "{file}: {run:?}");
            }
        } else {
            let workspace = if row == 1 || row == 5 { "sample" } else { "b" };
            let expected = format!("build --profile test --keep-going --message-format=json --manifest-path {} -p tool-id --bins", top.join(workspace).join("Cargo.toml").display());
            assert!(calls.contains(&expected), "expected {expected}; got {calls:?}");
            if row == 4 {
                let failed = format!("--manifest-path {}", top.join("a/Cargo.toml").display());
                let holder = format!("--manifest-path {}", top.join("b/Cargo.toml").display());
                let first = calls.iter().position(|line| line.starts_with("metadata ") && line.contains(&failed));
                let second = calls.iter().position(|line| line.starts_with("metadata ") && line.contains(&holder));
                assert!(matches!((first, second), (Some(a), Some(b)) if a < b), "{calls:?}");
            }
        }
    }

    macro_rules! owner_rows {
        ($($name:ident: $row:expr),+ $(,)?) => { $(#[test] fn $name() { owner($row); })+ };
    }

    owner_rows! {
        path_dependency_in_case_workspace: 1,
        path_dependency_in_other_workspace: 2,
        owner_absent_from_listed_workspaces: 3,
        failing_root_before_holder: 4,
        nested_owner_never_gets_a_lock: 5,
    }
}
