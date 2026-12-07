use std::fs::File;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::scratch_repo::Scratch;

#[test]
fn clean_removes_old_evidence_and_is_safe_to_repeat() {
    let repo = Scratch::fixture();
    let now = SystemTime::now();
    let now_ms = now.duration_since(UNIX_EPOCH).unwrap().as_millis();
    let old_age = Duration::from_secs(40 * 86400);
    let old_log = ".jin/logs/0123456789abcdef.log";
    let new_log = ".jin/logs/fedcba9876543210.log";
    let old_folder = format!(".jin/moved-results/{}", now_ms - old_age.as_millis());
    let old_results = format!("{old_folder}/results.xml");
    let new_results = format!(".jin/moved-results/{}/results.xml", now_ms - 60_000);
    repo.write(new_log, "new log");
    repo.write(&new_results, "new results");

    for args in [&["clean"][..], &["clean", "--json"][..]] {
        repo.write(old_log, "old log");
        File::options().write(true).open(repo.0.join(old_log)).unwrap()
            .set_modified(now - old_age).unwrap();
        repo.write(&old_results, "old results");
        let (code, out, err) = repo.run(args);
        assert_eq!(code, 0, "{args:?}: {out} {err}");
        if args.len() == 1 {
            let removed: Vec<_> = out.lines().filter(|line| line.starts_with("removed ")).collect();
            assert_eq!(removed, [format!("removed {old_log}"), format!("removed {old_results}")]);
            assert_eq!(out.lines().last(), Some("next: ccjin run"));
        } else {
            assert_eq!(out.lines().count(), 1);
            let result: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(result["verb"], "clean");
            assert_eq!(result["older_than_ms"], 2_592_000_000u64);
            assert_eq!(result["logs"], json!([old_log]));
            assert_eq!(result["moved_results"], json!([old_results]));
            assert_eq!(result["exit"], 0);
            assert_eq!(result["next"], "ccjin run");
        }
        assert!(!repo.0.join(old_log).exists());
        assert!(!repo.0.join(&old_results).exists());
        assert!(!repo.0.join(&old_folder).exists());
        assert!(repo.0.join(new_log).is_file());
        assert!(repo.0.join(&new_results).is_file());
    }

    let (code, out, err) = repo.run(&["clean", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let result: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(result["logs"], json!([]));
    assert_eq!(result["moved_results"], json!([]));

    let empty = Scratch::fixture();
    assert!(!empty.0.join(".jin").exists());
    let (code, out, err) = empty.run(&["clean"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(!empty.0.join(".jin").exists());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "chflags uchg: not proven that root cannot unlink a user-immutable file; run with --ignored as non-root"]
fn clean_reports_removal_failures_and_exits_5() {
    use std::path::PathBuf;

    struct ClearImmutable(PathBuf);
    impl Drop for ClearImmutable {
        fn drop(&mut self) {
            let _ = procio::run(&procio::Cmd {
                args: vec!["nouchg".into(), self.0.clone().into_os_string()],
                ..procio::Cmd::new("chflags")
            });
        }
    }

    let repo = Scratch::fixture();
    let now = SystemTime::now();
    let old_age = Duration::from_secs(40 * 86400);
    let now_ms = now.duration_since(UNIX_EPOCH).unwrap().as_millis();
    let old_folder = format!(".jin/moved-results/{}", now_ms - old_age.as_millis());
    let old_results = format!("{old_folder}/results.xml");
    let old_log = ".jin/logs/0123456789abcdef.log";
    repo.write(&old_results, "old results");
    let immutable = ClearImmutable(repo.0.join(&old_results));
    let changed = procio::run(&procio::Cmd {
        args: vec!["uchg".into(), immutable.0.clone().into_os_string()],
        ..procio::Cmd::new("chflags")
    }).unwrap();
    assert_eq!(changed.code, Some(0), "{changed:?}");

    let mut runs = Vec::new();
    for args in [&["clean"][..], &["clean", "--json"][..]] {
        repo.write(old_log, "old log");
        File::options().write(true).open(repo.0.join(old_log)).unwrap()
            .set_modified(now - old_age).unwrap();
        runs.push(repo.run(args));
    }
    assert!(repo.0.join(&old_results).is_file());

    let (code, out, err) = &runs[0];
    assert_eq!(*code, 5, "{out} {err}");
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0], format!("removed {old_log}"));
    assert_eq!(lines[1], format!("failed {old_results}: Operation not permitted (os error 1)"));
    assert_eq!(lines[2], "ccjin clean: removed 1 log and 0 moved results files older than 30d; receipts are kept");
    assert_eq!(lines[3], "next: 1 path in the store could not be removed or listed; run ccjin clean again");

    let (code, out, err) = &runs[1];
    assert_eq!(*code, 5, "{out} {err}");
    assert_eq!(out.lines().count(), 1);
    let result: Value = serde_json::from_str(out).unwrap();
    assert_eq!(result["verb"], "clean");
    assert_eq!(result["older_than_ms"], 2_592_000_000u64);
    assert_eq!(result["logs"], json!([old_log]));
    assert_eq!(result["moved_results"], json!([]));
    assert_eq!(result["failed"], json!([{ "path": old_results, "why": "Operation not permitted (os error 1)" }]));
    assert_eq!(result["exit"], 5);
    assert_eq!(result["next"], "1 path in the store could not be removed or listed; run ccjin clean again");
}
