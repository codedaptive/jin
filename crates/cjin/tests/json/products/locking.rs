//! Two independent proofs publish different programs to the same Cargo target.
use super::*;
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

fn project(value: &str) -> Fixture {
    let fixture = Fixture::new();
    let top = fixture.0.join("project");
    workspace(&top);
    fs::remove_file(top.join("app/build.rs")).unwrap();
    fs::write(top.join("app/src/main.rs"), MAIN.replace("env!(\"VALUE\")", &format!("{value:?}"))).unwrap();
    fixture.config("caller_env=['TURN']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']");
    let pause = fixture.0.join("pause");
    let ready = fixture.0.join("ready");
    let test = format!(r#"
#[test] fn launch() {{
    if std::path::Path::new({pause:?}).exists() {{
        std::fs::write({ready:?}, "").unwrap();
        for _ in 0..1000 {{
            if !std::path::Path::new({pause:?}).exists() {{ break; }}
            std::thread::sleep(std::time::Duration::from_millis(10));
        }}
    }}
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_visitor")).output().unwrap();
    assert_eq!(out.stdout, b"v1-{value}");
}}"#);
    fs::write(top.join("app/tests/launch.rs"), test).unwrap();
    cjin_repo_git::git_lines(&top, &["add", "-A"]).unwrap();
    fixture
}

fn start(f: &Fixture, target: &Path, turn: &str) -> Child {
    let mut cmd = f.command();
    prepare(f, &mut cmd);
    cmd.env("CJIN_STATE_DIR", f.0.join("state")).env("CARGO_TARGET_DIR", target).env("TURN", turn)
        .args(["prove", "--record", "--json"]).stdout(Stdio::piped())
        .stderr(fs::File::create(f.0.join("stderr")).unwrap()).spawn().unwrap()
}

fn result(child: Child, code: i32) -> Value {
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    let test = &report["tests"][0];
    serde_json::json!([report["exit"], report["inventory"], report["ran"], report["remaining"],
        test["test"], test["outcome"], test["answered"], report["refusal"]])
}

fn wait_for(child: &mut Child, check: impl Fn() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(child.try_wait().unwrap().is_none(), "child exited before rendezvous");
        assert!(start.elapsed() < Duration::from_secs(9), "missing rendezvous");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn contend(kill: bool) {
    let first = project("first");
    let second = project("second");
    let target = first.0.join("project/target");
    let serial = |f: &Fixture| {
        result(start(f, &target, "serial"), 5);
        result(start(f, &target, "serial"), 0)
    };
    let first_result = (!kill).then(|| serial(&first));
    let second_result = serial(&second);
    let pause = first.0.join("pause");
    fs::write(&pause, "").unwrap();
    let mut holder = start(&first, &target, "parallel");
    wait_for(&mut holder, || first.0.join("ready").exists());
    if kill {
        let cancelled = project("cancelled");
        let mut blocked = start(&cancelled, &target, "parallel");
        wait_for(&mut blocked, || fs::read_to_string(cancelled.0.join("stderr")).unwrap().contains("cjin: waiting for "));
        blocked.kill().unwrap();
        assert!(!blocked.wait().unwrap().success());
    }
    let mut waiter = start(&second, &target, "parallel");
    let stderr = || fs::read_to_string(second.0.join("stderr")).unwrap();
    wait_for(&mut waiter, || stderr().contains("cjin: waiting for "));
    let expected = format!("cjin: waiting for cjin {} in {} to finish with {}", holder.id(),
        first.0.join("project").canonicalize().unwrap().display(), target.canonicalize().unwrap().display());
    assert!(stderr().contains(&expected), "{}", stderr());
    if kill {
        holder.kill().unwrap();
        assert!(!holder.wait().unwrap().success());
    }
    fs::remove_file(pause).unwrap();
    if let Some(expected) = first_result {
        assert_eq!(result(holder, 0), expected);
    }
    assert_eq!(result(waiter, 0), second_result);
    assert_eq!(stderr().matches("cjin: waiting for ").count(), 1);
}

#[test]
fn shared_target_waits_once_and_matches_sequential_proofs() { contend(false); }

#[test]
fn killing_the_holder_unblocks_the_waiter() { contend(true); }
