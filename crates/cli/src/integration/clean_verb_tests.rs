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
