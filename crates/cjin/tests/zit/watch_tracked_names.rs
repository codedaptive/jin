// codechi:test zit
#![cfg(unix)]

use crate::interpreter::interpreter;
use cjin_store::{Observations, Recorded, RegistrationIndex};
use std::{fs, os::unix::fs::PermissionsExt, process::{Command, Output}};

struct Fixture {
    repo: tempfile::TempDir,
    state: scratch_procs::StateTemp,
    label: &'static str,
}

impl Fixture {
    fn new(label: &'static str) -> Self {
        let repo = tempfile::tempdir().unwrap();
        let state = scratch_procs::StateTemp::new(tempfile::tempdir().unwrap());
        let top = repo.path();
        fs::create_dir_all(top.join("z")).unwrap();
        fs::create_dir(state.path().join("home")).unwrap();
        fs::write(top.join("jin.toml"), format!(
            "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&interpreter()).unwrap()
        )).unwrap();
        fs::write(top.join("z/__init__.py"), "").unwrap();
        fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
        let ting = state.path().join("ccting");
        fs::write(&ting, r##"#!/bin/sh
case "$1" in
  --version) echo '1.0.1 (fixture)' ;;
  status) echo '{"initialized":true,"projectPath":"'"$3"'","version":"1.0.1","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}' ;;
  tests) echo '{"tests":[{"path":"z/test_a.py","level":"zut"}]}' ;;
  affected) cat >/dev/null; echo '{"affectedTests":["z/test_a.py"],"testLevels":{"z/test_a.py":"zut"},"uncertainTests":[],"completeness":{"complete":true,"reasons":[]},"staleFiles":[]}' ;;
  *) exit 2 ;;
esac
"##).unwrap();
        fs::set_permissions(&ting, fs::Permissions::from_mode(0o700)).unwrap();
        let out = Command::new("git").current_dir(top).args(["init", "-q", "-b", "main"]).output().unwrap();
        assert!(out.status.success(), "{label}: stdout={}\nstderr={}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let fixture = Self { repo, state, label };
        fixture.commit();
        let id = cjin_repo_git::open_repo(fixture.repo.path()).unwrap().id;
        let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
        drop(cjin_store_db::open_store(fixture.state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap());
        fixture
    }

    fn write_test(&self, body: &str) {
        fs::write(self.repo.path().join("z/test_a.py"), format!("# codechi:test zut\n{body}\n")).unwrap();
    }

    fn commit(&self) {
        for args in [&["-c", "core.excludesfile=/dev/null", "add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"]] {
            let out = Command::new("git").current_dir(self.repo.path()).args(args).output().unwrap();
            assert!(out.status.success(), "{}: stdout={}\nstderr={}", self.label, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
    }

    fn prove(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cjin"))
            .current_dir(self.repo.path()).env_remove("CJIN_CONFIG")
            .env("CJIN_STATE_DIR", self.state.path()).env("HOME", self.state.path().join("home"))
            .env("CCTING_STATE_DIR", self.state.path().join("ting")).env("CCTING_DAEMON_RETRY_MS", "0")
            .env("CJIN_CCTING", self.state.path().join("ccting"))
            .args(["prove", "--level", "zut", "--full", "--because", "x", "--jobs", "1"]).output().unwrap()
    }
}

#[test]
fn a_name_added_in_a_tracked_folder_during_a_run_is_not_kept() {
    let (label, folder) = ("tracked dot folder", ".config");
    let f = Fixture::new(label);
    let dir = f.repo.path().join(folder);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("settings.toml"), "tracked").unwrap();
    f.write_test(&format!("import os\ndef test_a():\n    os.listdir({:?})", dir.to_str().unwrap()));
    f.commit();
    let out = f.prove();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{label}: stdout={stdout}\nstderr={stderr}");
    let id = cjin_repo_git::open_repo(f.repo.path()).unwrap().id;
    let open = || cjin_store_db::open_store(f.state.path(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let test = "py:z/test_a.py::test_a";
    let passes = |db: &cjin_store_db::Database| -> Vec<(String, String)> {
        let observed = db.observations_of(&[test.to_string()]).unwrap();
        observed.iter().flat_map(|((_, key), records)| records.iter().filter_map(move |record| match record {
            Recorded::Read(row) if row.outcome == "pass" => Some((key.clone(), row.id.clone())),
            _ => None,
        })).collect()
    };
    let db = open();
    let before = passes(&db);
    assert_eq!(before.len(), 1, "{label}: passes={before:?}\nstdout={stdout}\nstderr={stderr}");
    let rows = db.rows_of(test, &before[0].0).unwrap();
    assert!(rows.iter().any(|row| row.kind == cjin_rows::LIST && row.name == folder), "{label}: folder listing not traced; rows={rows:?}\nstdout={stdout}\nstderr={stderr}");
    drop(db);
    let (listed, edited) = (f.state.path().join("listed"), f.state.path().join("edited"));
    for fifo in [&listed, &edited] {
        assert!(Command::new("mkfifo").arg(fifo).status().unwrap().success(), "{label}");
    }
    f.write_test(&format!(
        "import os\ndef test_a():\n    os.listdir({:?})\n    open({:?}, 'w').write('listed')\n    open({:?}).read()",
        dir.to_str().unwrap(), listed.to_str().unwrap(), edited.to_str().unwrap(),
    ));
    f.commit();
    let added = dir.join("added.toml");
    let editor = std::thread::spawn(move || {
        fs::read(&listed).unwrap();
        fs::write(&added, "x").unwrap();
        fs::remove_file(&added).unwrap();
        fs::write(&edited, "edited").unwrap();
    });
    let out = f.prove();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(5), "{label}: stdout={stdout}\nstderr={stderr}");
    let last = stdout.lines().rfind(|line| !line.trim().is_empty()).unwrap_or_default();
    assert!(last.starts_with(&format!("{folder} changed while {test} ran.")) && last.ends_with("Repeat the same command."),
        "{label}: stdout={stdout}\nstderr={stderr}");
    assert_eq!(stdout.lines().filter(|line| line.contains(&format!("{folder} changed while"))).collect::<Vec<_>>(), [last], "{label}: stdout={stdout}\nstderr={stderr}");
    assert!(last.contains("tests left") && last.contains(test), "{label}: stdout={stdout}\nstderr={stderr}");
    assert_eq!(passes(&open()), before, "{label}: stdout={stdout}\nstderr={stderr}");
    editor.join().unwrap();
}
