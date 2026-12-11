#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use super::run_verb_support_tests::cargo_repo;
use super::scratch_repo::Scratch;
use crate::moot::MootEnv;

const NOW: u64 = 1_704_153_600; // 2024-01-02T00:00:00Z

fn invoke(repo: &Scratch, home: &Scratch, env: &MootEnv, args: &[&str]) -> (u8, Vec<u8>, Vec<u8>) {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = crate::run_main_env(
        &args, &crate::seam::Wired, &repo.0, Some(&home.0), None, None, None, NOW, env, &mut out, &mut err,
    );
    (code, out, err)
}

fn flaky_repo(home: &Scratch) -> Scratch {
    let marker = home.0.join("flaky-marker");
    cargo_repo(&format!(
        "#[test] fn test_flicker() {{\n\
         let path = std::path::Path::new({:?});\n\
         if path.exists() {{ std::fs::remove_file(path).unwrap(); }}\n\
         else {{ std::fs::write(path, b\"first\").unwrap(); panic!(\"first run fails\"); }}\n}}\n",
        marker.to_str().unwrap()
    ))
}

fn stand_in(bin: &Scratch, hang: bool) -> MootEnv {
    let record = bin.0.join("calls");
    bin.write("mootx01", &format!(
        "#!/bin/sh\nprintf '%s\\0' \"$@\" >> '{}'\nprintf '\\0' >> '{}'\n{}\n",
        record.display(), record.display(), if hang { "exec /bin/sleep 1000" } else { "exit 0" }
    ));
    fs::set_permissions(bin.0.join("mootx01"), fs::Permissions::from_mode(0o755)).unwrap();
    MootEnv { path: Some(bin.0.clone().into_os_string()), ..Default::default() }
}

fn calls(bin: &Scratch) -> Vec<Vec<String>> {
    let bytes = fs::read(bin.0.join("calls")).unwrap_or_default();
    bytes.split(|byte| *byte == 0).fold(vec![Vec::new()], |mut calls, arg| {
        if arg.is_empty() {
            if !calls.last().unwrap().is_empty() { calls.push(Vec::new()); }
        } else {
            calls.last_mut().unwrap().push(String::from_utf8(arg.to_vec()).unwrap());
        }
        calls
    }).into_iter().filter(|call| !call.is_empty()).collect()
}

fn arg<'a>(call: &'a [String], flag: &str) -> &'a str {
    let position = call.iter().position(|part| part == flag).unwrap();
    &call[position + 1]
}

fn assert_filing(call: &[String], repo: &Path, time: &str) {
    assert_eq!(&call[..2], ["query", "file_memory"]);
    assert_eq!(arg(call, "--location"), format!("ccjin/{}", repo.file_name().unwrap().to_str().unwrap()));
    assert_eq!(arg(call, "--kind"), "prose");
    assert_eq!(arg(call, "--exportability"), "private");
    assert_eq!(arg(call, "--event_time"), time);
}

#[test]
fn flaky_run_files_once_and_receipt_answer_does_not_file() {
    let home = Scratch::new();
    let repo = flaky_repo(&home);
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    home.write(".config/ccjin/config.toml", "moot = true\n");

    let (code, out, err) = invoke(&repo, &home, &env, &["run", "--json"]);
    assert_eq!(code, 7, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    let answer: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(answer["checks"][0]["verdict"], "flaky");
    assert_eq!(answer["checks"][0]["answered"], false);
    let recorded = calls(&bin);
    assert_eq!(recorded.len(), 1);
    assert_filing(&recorded[0], &repo.0, "2024-01-02T00:00:00Z");
    assert!(arg(&recorded[0], "--content").contains("test_flicker"));

    let (code, out, err) = invoke(&repo, &home, &env, &["run", "--json"]);
    assert_eq!(code, 7, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    let answer: serde_json::Value = serde_json::from_slice(&out).unwrap();
    assert_eq!(answer["checks"][0]["answered"], true);
    assert_eq!(calls(&bin), recorded);
}

#[test]
fn previous_day_summary_is_filed_once() {
    let repo = Scratch::fixture();
    let home = Scratch::new();
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    home.write(".config/ccjin/config.toml", "moot = true\n");
    // The top as ccjin records it: git's top, with any symlink in the temp path resolved.
    let top = fs::canonicalize(&repo.0).unwrap().display().to_string();
    let line = serde_json::json!({
        "time": "2024-01-01T12:00:00Z", "top": top, "folder": top,
        "checks": [{"id": "demo", "receipt": "abc", "answered": false, "verdict": "proven",
                    "started_ms": 0, "wall_seconds": 1.0}]
    });
    home.write(".local/state/ccjin/runs.jsonl", &format!("{line}\n"));

    let (code, out, err) = invoke(&repo, &home, &env, &["run"]);
    assert_eq!(code, 0, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    let recorded = calls(&bin);
    assert_eq!(recorded.len(), 1);
    assert_filing(&recorded[0], &repo.0, "2024-01-01T00:00:00Z");
    assert!(arg(&recorded[0], "--content").contains("day 2024-01-01"));
    assert!(arg(&recorded[0], "--content").contains("calls 1"));
    let days = fs::read_to_string(home.0.join(".local/state/ccjin/moot-days")).unwrap();
    assert_eq!(days.lines().collect::<Vec<_>>(), [format!("2024-01-01\t{top}")]);

    let (code, out, err) = invoke(&repo, &home, &env, &["run"]);
    assert_eq!(code, 0, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    assert_eq!(calls(&bin), recorded);
}

#[test]
fn timed_out_filing_pauses_the_next_event_without_changing_exit() {
    let home = Scratch::new();
    let repo = flaky_repo(&home);
    let bin = Scratch::new();
    let env = stand_in(&bin, true);
    let off = invoke(&repo, &home, &env, &["run", "--json"]);
    assert_eq!(off.0, 7, "{} {}", String::from_utf8_lossy(&off.1), String::from_utf8_lossy(&off.2));
    home.write(".config/ccjin/config.toml", "moot = true\n");

    let first = invoke(&repo, &home, &env, &["run", "--fresh", "--json"]);
    assert_eq!(first.0, off.0);
    let recorded = calls(&bin);
    assert_eq!(recorded.len(), 1);
    assert!(home.0.join(".local/state/ccjin/moot-paused").exists());

    let second = invoke(&repo, &home, &env, &["run", "--fresh", "--json"]);
    assert_eq!(second.0, off.0);
    let answer: serde_json::Value = serde_json::from_slice(&second.1).unwrap();
    assert_eq!(answer["checks"][0]["verdict"], "flaky");
    assert_eq!(answer["checks"][0]["answered"], false);
    assert_eq!(calls(&bin), recorded);
}

#[test]
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn learn_cover_gap_exit_two_files_events() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    home.write(".config/ccjin/config.toml", "moot = true\n");
    let command = vec![
        std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
        "--ignored".into(), "--exact".into(),
        "integration::learn_verb_tests::helper_reads_star_fixture".into(),
        "--nocapture".into(), "--test-threads=1".into(),
    ];
    repo.write("src/main.txt", "source");
    repo.write("fixtures/st*r/data.txt", "fixture");
    repo.write("fixtures/st*r/other.txt", "not read");
    repo.write("fixtures/other.txt", "not read");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\nenv = {{ JIN_CLI_LEARN_STAR = \"1\" }}\n"
    ));
    repo.commit("learn star fixture");

    let (code, out, err) = invoke(&repo, &home, &env, &["learn"]);
    assert_eq!(code, 2, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    assert!(String::from_utf8_lossy(&out).contains("cover leaves out"));
    let recorded = calls(&bin);
    assert_eq!(recorded.len(), 1);
    assert!(arg(&recorded[0], "--content").contains("cover leaves out"));
}

#[test]
fn learn_missing_check_file_exit_two_does_not_file() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    home.write(".config/ccjin/config.toml", "moot = true\n");
    // A day before NOW in this repository: an answer that wrongly carried events would file its summary.
    let top = fs::canonicalize(&repo.0).unwrap().display().to_string();
    let line = serde_json::json!({
        "time": "2024-01-01T12:00:00Z", "top": top, "folder": top,
        "checks": [{"id": "demo", "receipt": "abc", "answered": false, "verdict": "proven",
                    "started_ms": 0, "wall_seconds": 1.0}]
    });
    home.write(".local/state/ccjin/runs.jsonl", &format!("{line}\n"));

    let (code, out, err) = invoke(&repo, &home, &env, &["learn"]);
    assert_eq!(code, 2, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    assert!(calls(&bin).is_empty());
}

#[test]
fn run_exit_two_does_not_file_even_when_a_check_meets_an_event() {
    let home = Scratch::new();
    let repo = flaky_repo(&home);
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    home.write(".config/ccjin/config.toml", "moot = true\n");
    let checks = fs::read_to_string(repo.0.join("jin.toml")).unwrap();
    repo.write("jin.toml", &format!("{checks}\n[[check]]\nid = \"other\"\nkind = \"command\"\nrun = \"git status\"\n"));
    repo.commit("add other check");
    let bad = "validation/jin/other/0123456789abcdef.json";
    repo.write(bad, "{}\n");

    let (code, out, err) = invoke(&repo, &home, &env, &["run", "--json"]);
    assert_eq!(code, 2, "{} {}", String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    let answer: serde_json::Value = serde_json::from_slice(&out).unwrap();
    let demo = answer["checks"].as_array().unwrap().iter().find(|check| check["id"] == "demo").unwrap();
    assert_eq!(demo["verdict"], "flaky");
    assert_eq!(demo["answered"], false);
    assert!(String::from_utf8_lossy(&out).contains(bad));
    assert!(calls(&bin).is_empty());
}

#[test]
fn enabled_moot_leaves_answer_unchanged() {
    let home = Scratch::new();
    let repo = flaky_repo(&home);
    let bin = Scratch::new();
    let env = stand_in(&bin, false);
    let first = invoke(&repo, &home, &env, &["run", "--json"]);
    assert_eq!(first.0, 7);
    let top = fs::canonicalize(&repo.0).unwrap().display().to_string();
    let prior = serde_json::json!({
        "time": "2024-01-01T12:00:00Z", "top": top, "folder": top,
        "checks": [{"id": "demo", "receipt": "abc", "answered": false, "verdict": "flaky",
                    "started_ms": 0, "wall_seconds": 1.0}]
    });
    home.write(".local/state/ccjin/runs.jsonl", &format!("{prior}\n"));
    let mut failed = Vec::new();
    for (name, args) in [("plain", &["run"][..]), ("json", &["run", "--json"][..])] {
        let result = std::panic::catch_unwind(|| {
            home.write(".config/ccjin/config.toml", "");
            let baseline = invoke(&repo, &home, &env, args);
            assert_eq!(baseline.0, 7);
            let before = calls(&bin).len();
            home.write(".config/ccjin/config.toml", "moot = true\n");
            let actual = invoke(&repo, &home, &env, args);
            assert_eq!(actual, baseline, "{args:?}");
            assert!(calls(&bin).len() > before, "{args:?}");
        });
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
        let days = home.0.join(".local/state/ccjin/moot-days");
        if days.exists() { fs::remove_file(days).unwrap(); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn disabled_or_absent_moot_leaves_answer_unchanged() {
    let cases = ["off", "override", "missing"];
    let mut failed = Vec::new();
    for name in cases {
        let result = std::panic::catch_unwind(|| {
            let home = Scratch::new();
            let repo = flaky_repo(&home);
            let bin = Scratch::new();
            let empty_bin = Scratch::new();
            let mut env = stand_in(&bin, false);
            let first = invoke(&repo, &home, &env, &["run", "--json"]);
            assert_eq!(first.0, 7);
            let top = repo.0.display().to_string();
            let prior = serde_json::json!({
                "time": "2024-01-01T12:00:00Z", "top": top, "folder": top,
                "checks": [{"id": "demo", "receipt": "abc", "answered": false, "verdict": "flaky",
                            "started_ms": 0, "wall_seconds": 1.0}]
            });
            home.write(".local/state/ccjin/runs.jsonl", &format!("{prior}\n"));
            for args in [&["run"][..], &["run", "--json"][..]] {
                home.write(".config/ccjin/config.toml", "");
                let baseline = invoke(&repo, &home, &env, args);
                assert_eq!(baseline.0, 7);
                if name != "off" { home.write(".config/ccjin/config.toml", "moot = true\n"); }
                if name == "override" { env.moot_var = Some("0".into()); }
                if name == "missing" { env.path = Some(empty_bin.0.clone().into_os_string()); }
                let actual = invoke(&repo, &home, &env, args);
                assert_eq!(actual, baseline, "{name} {args:?}");
                assert!(calls(&bin).is_empty(), "{name} {args:?}");
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "ok" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
