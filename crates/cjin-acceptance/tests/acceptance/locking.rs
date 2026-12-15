// codechi:test rit
//! Product locking: two independent proofs that publish programs to the same Cargo target take turns, and the one
//! that waits says for whom.
use super::*;
use std::fs;
use std::process::{Child, Stdio};
use std::time::Duration;

const MAIN: &str = r#"fn main() { print!("v1-{}", env!("CARGO_PKG_NAME")); }"#;

/// A package with a program and a test that launches it; with `pause` present the test says it started (`ready`)
/// and waits until `pause` is gone.
fn project(name: &str, scratch: &std::path::Path) -> Repo {
    let repo = Repo::cargo(&[name], "");
    repo.package(name, &format!("[[bin]]\nname='{name}'\npath='src/main.rs'\ntest=false"));
    repo.write(&format!("{name}/src/main.rs"), MAIN);
    let (pause, ready) = (scratch.join("pause"), scratch.join(format!("ready-{name}")));
    repo.write(&format!("{name}/tests/launch.rs"), &format!(r#"
#[test] fn test_launch() {{
    if std::path::Path::new({pause:?}).exists() {{
        std::fs::write({ready:?}, "").unwrap();
        while std::path::Path::new({pause:?}).exists() {{
            std::thread::sleep(std::time::Duration::from_millis(10));
        }}
    }}
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_{name}")).output().unwrap();
    assert_eq!(out.stdout, b"v1-{name}");
}}"#));
    repo.commit();
    repo
}

/// Proves until the launch test has run once: the first proof learns the program and asks to be repeated.
fn settle(repo: &Repo) {
    for _ in 0..3 {
        let out = repo.cjin(&["prove", "--level", "zut", "--full", "--because", "the fixture asks", "--json"]).output().unwrap();
        match out.status.code() {
            Some(0) => return,
            Some(5) => continue,
            other => panic!("{other:?}: {out:?}"),
        }
    }
    panic!("the launch test never settled");
}

fn start(repo: &Repo, stderr: &std::path::Path) -> Child {
    repo.cjin(&["prove", "--json"]).stdout(Stdio::piped()).stderr(fs::File::create(stderr).unwrap()).spawn().unwrap()
}

fn wait_for(child: &mut Child, check: impl Fn() -> bool) {
    while !check() {
        assert!(child.try_wait().unwrap().is_none(), "the proof exited before the rendezvous");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_shared_target_is_taken_in_turn_and_the_waiter_names_the_holder() {
    let scratch = tempfile::tempdir().unwrap();
    let first = project("lockfirst", scratch.path());
    let second = project("locksecond", scratch.path());
    settle(&first);
    settle(&second);
    for (repo, name) in [(&first, "lockfirst"), (&second, "locksecond")] {
        let test = format!("{name}/tests/launch.rs");
        let text = fs::read_to_string(repo.root.join(&test)).unwrap();
        repo.write(&test, &format!("{text}\n// edited\n"));
    }
    let pause = scratch.path().join("pause");
    fs::write(&pause, "").unwrap();
    let mut holder = start(&first, &scratch.path().join("holder"));
    wait_for(&mut holder, || scratch.path().join("ready-lockfirst").exists());
    let log = scratch.path().join("waiter");
    let mut waiter = start(&second, &log);
    let said = || fs::read_to_string(&log).unwrap();
    wait_for(&mut waiter, || said().lines().any(|line| line.starts_with("cjin: waiting for ")));
    let expected = format!("cjin: waiting for cjin {} in {}", holder.id(), first.root.canonicalize().unwrap().display());
    assert!(said().contains(&expected), "{}", said());
    fs::remove_file(&pause).unwrap();
    for child in [holder, waiter] {
        let out = child.wait_with_output().unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
        assert_eq!(out.status.code(), Some(0), "{report}");
        assert_eq!(report["ran"], 1, "{report}");
    }
    assert_eq!(said().matches("cjin: waiting for ").count(), 1, "{}", said());
}
