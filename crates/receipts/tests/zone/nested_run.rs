use std::{
    fs,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use receipts::{
    key_of, open_store, run_locked_staged, seal_receipt, Narrowing, RunAnswer, RunError, RunScope,
    StagedRunOutput, StartMark, Verdict,
};
use serde_json::json;
use tempfile::TempDir;

use crate::support::receipt;

#[test]
fn nested_run_refuses_ancestor_locks() {
    for (case, child_check, parallel) in [
        ("folder", "inner", false),
        ("parallel", "outer", true),
        ("token", "inner", false),
    ] {
        let repo = TempDir::new().unwrap();
        let mut store = open_store(repo.path()).unwrap();
        let (sealed, scope, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
        let mut plain = sealed.receipt;
        plain.check.id = "outer".into();
        let key = key_of(&plain);
        let log = repo.path().join("run.log");
        fs::write(&log, b"log").unwrap();

        let answer = run_locked_staged(
            &mut store, "outer", &key, &Narrowing::default(), parallel, Duration::from_millis(20),
            &mut |_| {},
            |store| {
                run_child(repo.path(), case);
                assert!(open_store(repo.path()).unwrap().receipts(child_check).is_empty(), "{case}");
                let marks: Vec<_> = fs::read_dir(repo.path().join(".jin/marks"))
                    .unwrap().map(|entry| entry.unwrap().path()).collect();
                assert_eq!(marks.len(), 1, "{case}");
                let mark: StartMark = serde_json::from_slice(&fs::read(&marks[0]).unwrap()).unwrap();
                assert_eq!(mark.check, "outer", "{case}");
                assert_eq!(mark.pid, std::process::id(), "{case}");
                let staged = store.stage_log_path(&log).unwrap();
                plain.log = staged.log.clone();
                Ok(StagedRunOutput { sealed: seal_receipt(plain), test_names: names, scope, staged, results: json!({}) })
            },
        ).unwrap();
        assert!(matches!(answer, RunAnswer::Ran { .. }), "{case}");
    }
}

fn run_child(repo: &std::path::Path, case: &str) {
    let exe = std::env::current_exe().unwrap();
    let mut command = if case == "token" {
        let pid = std::process::id();
        let token = repo.join(".jin/tmp").join(receipts::run_token_name(pid, 42));
        fs::write(&token, "ccjin run token 1").unwrap();
        let mut shell = Command::new("sh");
        shell.args(["-c", r#"NESTED_LAUNCHER=$$ "$0" "$@" >/dev/null 2>&1 &"#])
            .arg(exe)
            .env("CCJIN_RUN_TOKEN", token)
            .env("NESTED_HOLDER", pid.to_string());
        shell
    } else {
        let mut direct = Command::new(exe);
        direct.env_remove("CCJIN_RUN_TOKEN").env_remove("NESTED_HOLDER");
        direct
    };
    let mut child = command
        .args(["--ignored", "--exact", "integration::nested_run::nested_child", "--nocapture"])
        .env("NESTED_RUN_REPO", repo)
        .env("NESTED_RUN_CASE", case)
        .spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let finished = repo.join("child-finished");
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "{case}: nested child failed: {status}");
            if case != "token" || finished.exists() {
                break;
            }
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("{case}: nested child did not finish within 120 seconds");
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(fs::read_to_string(finished).unwrap(), case);
}

#[test]
#[ignore]
fn nested_child() {
    let repo = std::path::PathBuf::from(std::env::var_os("NESTED_RUN_REPO").unwrap());
    let case = std::env::var("NESTED_RUN_CASE").unwrap();
    let (check, parallel, expected_lock) = match case.as_str() {
        "folder" | "token" => ("inner", false, ".jin/lock"),
        "parallel" => ("outer", true, ".jin/locks/outer"),
        _ => panic!("unexpected case: {case}"),
    };
    let expected = match std::env::var("NESTED_HOLDER") {
        Ok(pid) => {
            let launcher = std::env::var("NESTED_LAUNCHER").unwrap().parse::<u32>().unwrap();
            while std::os::unix::process::parent_id() == launcher {
                thread::yield_now();
            }
            pid.parse::<u32>().unwrap()
        }
        Err(_) => std::os::unix::process::parent_id(),
    };
    let mut store = open_store(&repo).unwrap();
    let (sealed, _, _) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let result = run_locked_staged(
        &mut store, check, &key_of(&sealed.receipt), &Narrowing::default(), parallel,
        Duration::from_millis(20), &mut |_| {}, |_| panic!("nested run must not start"),
    );
    match &result {
        Err(error @ RunError::Nested { holder, lock }) => {
            assert_eq!(*holder, expected);
            assert_eq!(lock, expected_lock);
            assert!(error.to_string().contains(expected_lock));
            assert!(error.to_string().contains(&holder.to_string()));
        }
        other => panic!("expected nested refusal, got {other:?}"),
    }
    fs::write(repo.join("child-result"), case).unwrap();
    fs::rename(repo.join("child-result"), repo.join("child-finished")).unwrap();
}
