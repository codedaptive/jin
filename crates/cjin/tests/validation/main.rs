// codechi:test validation
#![cfg(unix)]
#[path = "../support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "../support/fixture.rs"]
mod fixture;
#[path = "../support/throwaway_repo.rs"]
mod throwaway_repo;
mod ting_not_read_in_time;
mod bound_moves;
#[path = "../support/scratch_ting.rs"]
mod scratch_ting;
#[path = "../support/write.rs"]
mod write;
#[path = "../support/prove.rs"]
mod prove;
#[path = "../support/ready_ting.rs"]
mod ready_ting;
mod init;

use bound_moves::run_bounded;
use procio::Outcome;
use prove::prove;
use ready_ting::ready_ting;
use scratch_ting::ScratchTing;
use write::write;
use std::process::Command;

#[test]
fn a_stop_after_the_bound_keeps_no_progress() {
    let repo = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    let top = repo.path();
    let ting = ScratchTing::stand_in();
    ready_ting(&ting);
    write(top, "jin.toml", "levels = [\"zut\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n[limits]\ntest = \"3m\"\n");
    write(top, ".gitignore", "__pycache__/\n");
    let enabled = logs.path().join("enable_stop");
    let signalled = logs.path().join("sent_stop");
    let marker = format!("late-bound-stop-{}", logs.path().file_name().unwrap().to_str().unwrap());
    write(top, "z/test_a.py", &format!(r#"# codechi:test zut
import os
import signal
import subprocess
import time


def test_a():
    if not os.path.exists({enabled}):
        time.sleep(120)
        return
    pid = os.getppid()
    while pid > 1:
        command = subprocess.check_output(["ps", "-ww", "-p", str(pid), "-o", "command="], text=True).strip()
        if command.split()[0].endswith("/cjin") and {marker} in command:
            break
        pid = int(subprocess.check_output(["ps", "-p", str(pid), "-o", "ppid="], text=True).strip())
    else:
        raise AssertionError("marked cjin ancestor not found")
    os.kill(pid, signal.SIGSTOP)
    try:
        time.sleep(17)
        os.kill(pid, signal.SIGINT)
        open({signalled}, "w").close()
    finally:
        os.kill(pid, signal.SIGCONT)
    time.sleep(120)
"#, enabled = serde_json::to_string(enabled.to_str().unwrap()).unwrap(),
        marker = serde_json::to_string(&marker).unwrap(),
        signalled = serde_json::to_string(signalled.to_str().unwrap()).unwrap()));
    bound_moves::commit_all(top);
    let (warm, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--zone", "z", "--full", "--because", &marker, "--json", "--within", "15s", "--jobs", "1"],
        &[], logs.path(), std::time::Duration::from_secs(180));
    let first: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {warm:?}\n{out}\n{err}"));
    assert_eq!(warm.outcome, Outcome::Exited { code: 5 }, "{warm:?}\n{first}\n{err}");
    assert_eq!(first["exit"], 5, "{first}");
    assert_eq!(first["ran"], 0, "{first}");
    let tests = first["tests"].as_array().unwrap();
    assert_eq!(tests.len(), 1, "{first}");
    assert_eq!(tests[0]["test"], "py:z/test_a.py::test_a", "{first}");
    assert_eq!(tests[0]["outcome"], "unproven", "{first}");
    assert!(tests[0]["result_id"].is_null(), "{first}");
    std::fs::write(&enabled, "").unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--zone", "z", "--full", "--because", &marker, "--within", "15s", "--jobs", "1"],
        &[], logs.path(), std::time::Duration::from_secs(180));
    assert!(signalled.exists(), "{result:?}\n{out}\n{err}");
    assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{result:?}\n{out}\n{err}");
    assert!(out.contains("0 ran"), "{out}\n{err}");
    assert!(out.contains("1 test runs started") || out.contains("1 test runs were started"), "{out}\n{err}");
    let told = out.find("Jin was told to stop;").unwrap_or_else(|| panic!("{out}\n{err}"));
    let fault = out.find("tool fault: no-progress").unwrap_or_else(|| panic!("{out}\n{err}"));
    assert!(told < fault, "{out}\n{err}");
    assert_eq!(out.matches("tool fault: no-progress").count(), 1, "{out}\n{err}");

    std::fs::remove_file(&signalled).unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--zone", "z", "--full", "--because", &marker, "--json", "--within", "15s", "--jobs", "1"],
        &[], logs.path(), std::time::Duration::from_secs(180));
    let json: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {result:?}\n{out}\n{err}"));
    assert!(signalled.exists(), "{result:?}\n{json}\n{err}");
    assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{result:?}\n{json}\n{err}");
    assert_eq!(json["exit"], 4, "{json}");
    assert_eq!(json["fault"]["reason"], "no-progress", "{json}");
    assert_eq!(json["ran"], 0, "{json}");
    assert_eq!(json["remaining"], 1, "{json}");
    let refusal = json["refusal"].as_str().unwrap_or_default();
    assert!(refusal.contains("1 test runs started") || refusal.contains("1 test runs were started"), "{json}");
}

#[test]
fn a_pytest_run_the_bound_cuts_is_work_left_beside_a_saved_pass() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n\n[limits]\ntest = \"3m\"\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert True\n");
    write(top, "z/test_b.py", "# codechi:test zut\nimport time\n\n\ndef test_b():\n    end = time.monotonic() + 600\n    while time.monotonic() < end:\n\
        \x20       busy = time.process_time() + 0.01\n        while time.process_time() < busy:\n            pass\n        time.sleep(0.09)\n");
    bound_moves::commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let logs = tempfile::tempdir().unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--full", "--because", "the bound cuts a tracked run", "--json", "--within", "120s", "--jobs", "2"],
        &[], logs.path(), std::time::Duration::from_secs(300));
    let bounded: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {result:?}\n{out}\n{err}"));
    assert_ne!(bounded["fault"]["reason"], "git", "the run ended with a git tool fault, not the bound's result: {bounded}");
    assert_eq!(result.outcome, Outcome::Exited { code: 5 }, "{result:?}\n{bounded}\n{err}");
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64(), bounded["remaining"].as_i64()), (Some(5), Some(1), Some(1)), "{bounded}");
    assert!(bounded["fault"].is_null(), "{bounded}");
    let tests: Vec<_> = bounded["tests"].as_array().unwrap().iter()
        .map(|row| (row["test"].as_str().unwrap(), row["outcome"].as_str().unwrap(), row["result_id"].is_string())).collect();
    assert_eq!(tests, [("py:z/test_a.py::test_a", "pass", true), ("py:z/test_b.py::test_b", "unproven", false)], "{bounded}");
    assert!(bounded["work_stopped"].as_str().unwrap().starts_with("the bound passed; tests left: py:z/test_b.py::test_b (1)."), "{bounded}");
    assert!(!bounded.to_string().contains("roots not listed"), "{bounded}");
    assert!(bounded["findings"].to_string().contains("; repeat: cjin prove "), "{bounded}");
}

#[cfg(unix)]
#[test]
fn the_bound_holds_through_a_ting_call_that_never_ends() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    write(top, "z/test_a.py", "# codechi:test zut\n\n\ndef test_a():\n    assert True\n");
    let slow = tools.path().join("ccting");
    std::fs::write(&slow, "#!/bin/sh\nexec sleep 200\n").unwrap();
    std::fs::set_permissions(&slow, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--json", "--within", "10s"],
        &[("CJIN_CCTING", slow.into_os_string())], tools.path(), std::time::Duration::from_secs(60));
    assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{result:?}\n{out}\n{err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(value["exit"], 4, "{value}");
    assert_eq!(value["fault"]["reason"], "no-progress", "{value}");
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped; Ting last said no state.", top.canonicalize().unwrap().display());
    let lines: Vec<&str> = value["findings"].as_array().into_iter().flatten().chain([&value["refusal"]])
        .filter_map(serde_json::Value::as_str).flat_map(|text| text.split('\n')).collect();
    assert_eq!(lines.iter().filter(|line| **line == wait).count(), 1, "{value}");
    let bound_lines: Vec<&&str> = lines.iter().filter(|line| line.starts_with("the bound passed")).collect();
    assert_eq!(bound_lines.len(), 1, "{value}");
    assert!(bound_lines[0].ends_with("; how many tests are left is not yet known."), "git had not named the change: {value}");
    assert!(!bound_lines[0].contains("tests left:") && !bound_lines[0].contains("roots not listed"), "{value}");
    assert!(value.to_string().contains("0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{value}");
}

#[cfg(unix)]
#[test]
fn the_bound_holds_while_the_roots_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::stand_in();
    ready_ting(&ting);
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = [\"crates\"]\n");
    write(top, "Cargo.toml", "[workspace]\nmembers = [\"crates/a\"]\n");
    write(top, "crates/a/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    write(top, "crates/a/src/lib.rs", "");
    bound_moves::commit_all(top);
    let cargo = tools.path().join("cargo");
    std::fs::write(&cargo, "#!/bin/sh\nexec sleep 200\n").unwrap();
    std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--json", "--within", "20s"],
        &[("CARGO", cargo.into_os_string())], tools.path(), std::time::Duration::from_secs(60));
    assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{result:?}\n{out}\n{err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(value["exit"], 4, "{value}");
    assert_eq!(value["fault"]["reason"], "no-progress", "{value}");
    assert_eq!(value["ran"], 0, "{value}");
    assert!(!value.to_string().contains("the bound passed") && !value.to_string().contains("roots not listed"), "{value}");
    assert!(value.to_string().contains("0 test runs started, and neither a finished test nor the whole listing of a root was saved."), "{value}");
}

#[test]
fn the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    let slow = |seconds: u32| format!("# codechi:test zut\nimport time\n\n\ndef test_slow():\n    time.sleep({seconds})\n");
    write(top, "z/test_a.py", &slow(21));
    write(top, "z/test_b.py", &slow(21));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.call("init", top);
    let (_, full) = prove(top, &ting, &["--full", "--because", "stored durations", "--jobs", "2"]);
    write(top, "z/test_a.py", &slow(120));
    write(top, "z/test_b.py", &slow(120));
    let synced = ting.call("sync", top);
    let (out, bounded) = prove(top, &ting, &["--within", "20s"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(indexed.status.success() && synced.status.success(), "{indexed:?} {synced:?}");
    assert_eq!(full["ran"].as_i64(), Some(2), "{full}");
    let findings = bounded["findings"].to_string();
    assert_eq!(out.status.code(), Some(5), "{bounded}\nstderr: {stderr}");
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64(), bounded["remaining"].as_i64()), (Some(5), Some(0), Some(2)),
        "the bound stops the first after the root's listing was saved: {bounded}\nstderr: {stderr}");
    assert!(bounded["fault"].is_null() && findings.contains("; 1 test runs started in this invocation"),
        "the first file was not launched or the second was not held back: {bounded}\nstderr: {stderr}");
    let mut left: Vec<&str> = bounded["work_stopped"].as_str().unwrap()
        .strip_prefix("the bound passed; tests left: ").and_then(|rest| rest.split_once(" (2)."))
        .unwrap_or_else(|| panic!("the bound line does not name two tests left: {bounded}")).0.split(", ").collect();
    left.sort_unstable();
    assert_eq!(left, ["py:z/test_a.py::test_slow", "py:z/test_b.py::test_slow"], "{bounded}");
    assert!(!bounded.to_string().contains("roots not listed"), "{bounded}");
    let (again_out, again) = prove(top, &ting, &["--within", "20s"]);
    assert_eq!(again_out.status.code(), Some(4), "the first call kept no whole listing of z: {again}");
    assert_eq!((again["exit"].as_i64(), again["ran"].as_i64()), (Some(4), Some(0)), "{again}");
    assert_eq!(again["fault"]["reason"], "no-progress", "{again}");
}
