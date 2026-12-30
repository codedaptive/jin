// codechi:test zit
#[cfg(target_os = "macos")]
use super::*;

#[cfg(target_os = "macos")]
use super::{build_folders::git, fake::{config as fake_config, driver, tree, Answer}};
#[cfg(target_os = "macos")]
use std::{path::PathBuf, process::Command};

#[cfg(target_os = "macos")]
struct UnlockCopies {
    cached: PathBuf,
    working: PathBuf,
}

#[cfg(target_os = "macos")]
impl UnlockCopies {
    fn unlock(&self) -> (Vec<PathBuf>, bool) {
        let targets: Vec<_> = fs::read_dir(&self.working).into_iter().flatten().flatten()
            .map(|entry| entry.path().join("arch/debug/ATests.build"))
            .filter(|path| path.join("object").exists()).collect();
        let mut paths: Vec<_> = targets.iter().map(|path| path.join("object")).collect();
        paths.push(self.cached.clone());
        let mut ok = true;
        for path in paths {
            ok &= Command::new("/usr/bin/chflags").arg("nouchg").arg(path)
                .status().is_ok_and(|status| status.success());
        }
        (targets, ok)
    }
}

#[cfg(target_os = "macos")]
impl Drop for UnlockCopies {
    fn drop(&mut self) { self.unlock(); }
}

#[cfg(target_os = "macos")]
#[test]
fn a_stale_swift_target_that_cannot_be_removed_is_an_internal_fault() {
    let tmp = tempfile::tempdir().unwrap();
    let top = plain_path::canonical(tmp.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
    let source = "app/Tests/ATests/A.swift";
    let tracked = tree(&top, &[("app/Package.swift", "package\n"), (source, "test A\n")]);
    git(&top, &["init", "-q"]);
    git(&top, &["add", "app"]);
    git(&top, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "sample"]);
    let commit = git(&top, &["rev-parse", "HEAD"]);
    let described = r#"{"dependencies": [], "products": [], "targets": [
        {"c99name": "ATests", "name": "ATests", "path": "Tests/ATests", "sources": ["A.swift"], "type": "test"}]}"#;
    let dumped = r#"{"dependencies": [], "products": [], "targets": [
        {"name": "ATests", "type": "test", "path": "Tests/ATests", "exclude": [], "dependencies": []}]}"#;
    let (program, _) = driver(&top, &[Answer { root: "app", described: Some(described.into()), dumped: Some(dumped.into()) }], "", "");
    fs::write(top.join("fake-swift/build.sh"),
        "prev=\nfor arg in \"$@\"; do\n  if [ \"$prev\" = --scratch-path ]; then\n    mkdir -p \"$arg/arch/debug/ATests.build\"\n    echo object > \"$arg/arch/debug/ATests.build/object\"\n    break\n  fi\n  prev=\"$arg\"\ndone\n").unwrap();
    let (runner_config, jin) = fake_config(&["app"], &program);
    let state = top.join("state");
    let evaluator = Evaluator::new(&top).excluding(state.clone()).set_up().unwrap();
    let ctx = Execution { config: &jin, tracked: &tracked, evaluator: &evaluator, state: &state, tracer: &Procio, tools: None, events: None, permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed) };
    let ting = ting_fake::Fake::default();
    tracer_fake::settle(&top, Some(state.as_path()));
    let first = Swift::new(ctx, Some(&ting)).with_base(Some(commit.clone()));
    first.list(&runner_config, "app").unwrap();
    drop(first);
    let cached = state.join("swift/cache/app").join(&commit).join("arch/debug/ATests.build/object");
    assert!(cached.is_file());
    fs::write(top.join(source), "changed test A\n").unwrap();
    ctx.evaluator.forget();
    tracer_fake::settle(&top, Some(state.as_path()));
    let second = Swift::new(ctx, Some(&ting)).with_base(Some(commit.clone()));
    let unlock = UnlockCopies { cached, working: top.join(".git/ccjin") };
    let locked = Command::new("/usr/bin/chflags").arg("uchg").arg(&unlock.cached).status();
    let result = second.list(&runner_config, "app");
    let (targets, unlocked) = unlock.unlock();
    drop(unlock);
    assert!(locked.is_ok_and(|status| status.success()));
    assert!(unlocked);
    assert_eq!(targets.len(), 1, "the cached target was not copied to the working folder");
    let Err(ListingError::Pending { faults, stop: None, .. }) = result else { panic!("expected an internal fault") };
    let [met]: [_; 1] = faults.try_into().unwrap();
    assert_eq!(met.fault.reason, "internal");
    assert!(met.cause.contains(&format!("could not remove {}: ", targets[0].display())), "{}", met.cause);
    assert!(met.cause.contains(&std::io::Error::from_raw_os_error(1).to_string()), "{}", met.cause);
}
