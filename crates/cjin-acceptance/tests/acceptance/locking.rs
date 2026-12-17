// codechi:test rit
//! Product locking: of two independent proofs that publish programs to the same Cargo target, the second never waits
//! (ruling 50) and is never refused: it builds in a folder of its own, says so naming the one that holds the target,
//! and runs its tests, so two writers each record their own results (the k10 review).
use super::*;
use std::fs;
use std::process::{Child, Stdio};
use std::time::Duration;

const MAIN: &str = r#"fn main() { print!("v1-{}", env!("CARGO_PKG_NAME")); }"#;

/// A package with a program and a test that launches it; with its `pause-<name>` present the test says it started
/// (`ready-<name>`) and waits until that file is gone.
fn project(name: &str, scratch: &std::path::Path) -> Repo {
    let repo = Repo::cargo(&[name], "");
    repo.package(name, &format!("[[bin]]\nname='{name}'\npath='src/main.rs'\ntest=false"));
    repo.write(&format!("{name}/src/main.rs"), MAIN);
    let (pause, ready) = (scratch.join(format!("pause-{name}")), scratch.join(format!("ready-{name}")));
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

/// Proves the launch test once: the program it starts is learned, rebuilt and the test run again in the same proof.
fn settle(repo: &Repo) {
    let out = repo.cjin(&["prove", "--level", "zut", "--full", "--because", "the fixture asks", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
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
fn a_second_proof_on_a_held_target_builds_in_a_folder_of_its_own_and_names_the_holder() {
    let scratch = tempfile::tempdir().unwrap();
    let mut first = project("lockfirst", scratch.path());
    let mut second = project("locksecond", scratch.path());
    first.target = scratch.path().join("shared-target");
    second.target = first.target.clone();
    settle(&first);
    settle(&second);
    for (repo, name) in [(&first, "lockfirst"), (&second, "locksecond")] {
        let test = format!("{name}/tests/launch.rs");
        let text = fs::read_to_string(repo.root.join(&test)).unwrap();
        repo.write(&test, &format!("{text}\n// edited\n"));
    }
    let pause = scratch.path().join("pause-lockfirst");
    fs::write(&pause, "").unwrap();
    let mut holder = start(&first, &scratch.path().join("holder"));
    wait_for(&mut holder, || scratch.path().join("ready-lockfirst").exists());
    let started = std::time::Instant::now();
    let out = second.cjin(&["prove", "--json"]).output().unwrap();
    let waited = started.elapsed();
    fs::remove_file(&pause).unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(out.status.code(), Some(0), "{report}");
    assert_eq!(report["ran"], 1, "{report}");
    let holder_note = format!("is in use by cjin {} in {}", holder.id(), first.root.canonicalize().unwrap().display());
    let said = report["findings"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).any(|f| f.contains(&holder_note) && f.contains("a folder of its own"));
    assert!(said, "{report}");
    assert!(waited < Duration::from_secs(60), "the second proof waited {waited:?}");
    let out = holder.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}
