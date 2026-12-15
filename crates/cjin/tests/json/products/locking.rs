// codechi:test rit
//! Two independent proofs publish different programs to the same Cargo target.
use super::*;
use std::process::{Child, Stdio};
use std::time::Duration;

fn project(value: &str) -> Fixture {
    let fixture = Fixture::new();
    let top = fixture.0.join("project");
    workspace(&top, App::Plain(value));
    fixture.config("caller_env=['TURN']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['app']");
    let pause = fixture.0.join("pause");
    let ready = fixture.0.join("ready");
    let test = format!(r#"
#[test] fn launch() {{
    if std::path::Path::new({pause:?}).exists() {{
        std::fs::write({ready:?}, "").unwrap();
        while std::path::Path::new({pause:?}).exists() {{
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
        .args(["prove", "--json"]).stdout(Stdio::piped())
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

/// Only the suite deadline limits a live child. Fail promptly if it exits without signalling.
fn wait_for(child: &mut Child, check: impl Fn() -> bool) {
    while !check() {
        assert!(child.try_wait().unwrap().is_none(), "child exited before rendezvous");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Wait for the entire diagnostic, even when stderr arrives in several writes.
fn waiting(child: &mut Child, fixture: &Fixture) {
    wait_for(child, || announced(&fs::read_to_string(fixture.0.join("stderr")).unwrap()));
}

fn announced(stderr: &str) -> bool {
    stderr.split_inclusive('\n').any(|line| line.starts_with("cjin: waiting for ") && line.ends_with('\n'))
}

#[test]
fn the_waiter_must_finish_its_diagnostic_before_the_holder_is_released() {
    let partial = "starting\ncjin: waiting for cjin 42";
    assert!(!announced(partial));
    assert!(announced(&format!("{partial} in repo to finish with target\n")));
}

/// Teach the test its product identity without a separate discovery build.
/// Its first proof still has to build the program, run it and validate its inputs.
fn known_visitor(f: &Fixture) {
    use cjin_store::BuildReads;
    let repo = cjin_repo_git::open_repo(&f.0.join("project")).unwrap();
    let state = f.0.join("state");
    fs::create_dir_all(&state).unwrap();
    let db = cjin_store_db::open_store(&state, &repo.id, ccsrv_db::OpenMode::Write).unwrap();
    db.learn_program("rs:app/test/launch::launch", "app/bin/visitor").unwrap();
}

fn contend(kill: bool) {
    let first = project("first");
    let second = project("second");
    let target = first.0.join("project/target");
    known_visitor(&second);
    let first_result = (!kill).then(|| {
        known_visitor(&first);
        result(start(&first, &target, "serial"), 0)
    });
    let pause = first.0.join("pause");
    fs::write(&pause, "").unwrap();
    let mut holder = start(&first, &target, "parallel");
    wait_for(&mut holder, || first.0.join("ready").exists());
    if kill {
        let cancelled = project("cancelled");
        let mut blocked = start(&cancelled, &target, "parallel");
        waiting(&mut blocked, &cancelled);
        blocked.kill().unwrap();
        assert!(!blocked.wait().unwrap().success());
    }
    let mut waiter = start(&second, &target, "parallel");
    let stderr = || fs::read_to_string(second.0.join("stderr")).unwrap();
    waiting(&mut waiter, &second);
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
    let parallel = result(waiter, 0);
    assert_eq!(stderr().matches("cjin: waiting for ").count(), 1);
    // Changing TURN forces a real sequential run against the image the waiter published.
    assert_eq!(parallel, result(start(&second, &target, "serial"), 0));
}

#[test]
fn shared_target_waits_once_and_matches_sequential_proofs() { contend(false); }

#[test]
fn killing_the_holder_unblocks_the_waiter() { contend(true); }
