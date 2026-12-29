// codechi:test validation
use crate::{ready_ting, scratch_ting::ScratchTing, write};
use procio::{run_logged_measured, Cmd, Outcome, RunReport, RunSpec};
use std::ffi::OsString;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

pub(crate) fn commit_all(top: &Path) {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
}

pub(crate) fn run_bounded(ting: &ScratchTing, top: &Path, args: &[&str], extra_env: &[(&str, OsString)], logs: &Path, limit: Duration) -> (RunReport, String, String) {
    let mut base = ting.cjin();
    base.envs(extra_env.iter().cloned());
    let mut cmd = Cmd::new(base.get_program());
    cmd.args = args.iter().copied().map(Into::into).collect();
    cmd.cwd = Some(top.into());
    for (name, value) in base.get_envs() {
        match value {
            Some(value) => cmd.env.push((name.into(), value.into())),
            None => cmd.env_remove.push(name.into()),
        }
    }
    let stdout = logs.join("stdout");
    let mut spec = RunSpec::new(cmd, stdout.clone());
    spec.stderr_log = Some(logs.join("stderr"));
    spec.limit = Some(limit);
    spec.tick = Duration::from_millis(100);
    spec.kill_grace = Duration::from_millis(200);
    let result = run_logged_measured(&spec).run;
    let out = std::fs::read_to_string(stdout).unwrap();
    let err = std::fs::read_to_string(logs.join("stderr")).unwrap();
    (result, out, err)
}

#[test]
fn bound_moves_finished_tests_leave_no_bound_line() {
    let repo = tempfile::tempdir().unwrap();
    let logs = tempfile::tempdir().unwrap();
    let top = repo.path();
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write::write(top, "jin.toml", "levels = [\"zut\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write::write(top, ".gitignore", "__pycache__/\n");
    write::write(top, "z/test_a.py", "# codechi:test zut\ndef test_a():\n    assert True\n\ndef test_b():\n    assert True\n");
    let marker = logs.path().join("finish_entered");
    write::write(top, "z/conftest.py", &format!("import time\n\ndef pytest_sessionfinish(session, exitstatus):\n    if not session.config.option.collectonly:\n        open({}, 'w').close()\n        time.sleep(120)\n", serde_json::to_string(marker.to_str().unwrap()).unwrap()));
    commit_all(top);
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--zone", "z", "--full", "--because", "check the cut", "--within", "30s", "--json"],
        &[], logs.path(), Duration::from_secs(60));
    assert!(marker.exists(), "{result:?}\n{out}\n{err}");
    assert_eq!(result.outcome, Outcome::Exited { code: 0 }, "{result:?}\n{out}\n{err}");
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json["exit"], 0, "{json}");
    assert_eq!(json["ran"], 2, "{json}");
    assert_eq!(json["remaining"], 0, "{json}");
    let tests: Vec<_> = json["tests"].as_array().unwrap().iter()
        .map(|row| (row["test"].as_str().unwrap(), row["outcome"].as_str().unwrap())).collect();
    assert_eq!(tests, [("py:z/test_a.py::test_a", "pass"), ("py:z/test_a.py::test_b", "pass")], "{json}");
    assert!(!out.contains("the bound passed"), "{json}");
}

#[test]
fn bound_moves_scope_open_git_cut_is_no_progress() {
    use std::os::unix::fs::PermissionsExt;

    let repo = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = repo.path();
    let ting = ScratchTing::stand_in();
    ready_ting::ready_ting(&ting);
    write::write(top, "jin.toml", "levels = [\"zut\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write::write(top, "z/test_a.py", "# codechi:test zut\ndef test_a():\n    pass\n");
    commit_all(top);
    let real_git = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|path| path.metadata().is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0))
        .unwrap().canonicalize().unwrap();
    let marker = tools.path().join("ls_tree_entered");
    let quote = |path: &std::path::Path| path.to_str().unwrap().replace('\'', "'\\''");
    let git = tools.path().join("git");
    std::fs::write(&git, format!(
        "#!/bin/sh\nif [ \"$3\" = ls-tree ]; then\n  : > '{}'\n  exec sleep 120\nfi\nexec '{}' \"$@\"\n", quote(&marker), quote(&real_git)
    )).unwrap();
    std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(tools.path().to_path_buf())
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))).unwrap();
    let (result, out, err) = run_bounded(&ting, top,
        &["prove", "--level", "zut", "--base", "HEAD", "--within", "20s", "--json"],
        &[("PATH", path)], tools.path(), Duration::from_secs(60));
    assert!(marker.exists(), "{result:?}\n{out}\n{err}");
    assert_eq!(result.outcome, Outcome::Exited { code: 4 }, "{result:?}\n{out}\n{err}");
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json["exit"], 4, "{json}");
    assert_eq!(json["fault"]["reason"], "no-progress", "{json}");
    assert_eq!(out.matches("0 test runs started, and neither a finished test nor the whole listing of a root was saved.").count(), 1, "{json}");
    let lines: Vec<&str> = json["findings"].as_array().into_iter().flatten().chain([&json["refusal"]])
        .filter_map(serde_json::Value::as_str).flat_map(|text| text.split('\n')).collect();
    let bound: Vec<&&str> = lines.iter().filter(|line| line.starts_with("the bound passed")).collect();
    assert_eq!(bound.len(), 1, "{json}");
    let unknown = "; how many tests are left is not yet known.";
    assert!(bound[0].contains(unknown), "{json}");
    assert!(bound[0].split_once(unknown).unwrap().1.contains("git ls-tree"), "{json}");
    assert_eq!(out.matches("the bound passed").count(), 1, "{json}");
}
