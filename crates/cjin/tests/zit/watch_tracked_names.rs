// codechi:test zit
#![cfg(unix)]

use crate::interpreter::interpreter;
use cjin_store::{Observations, Recorded, RegistrationIndex};
use std::{fs, io::{Read, Write}, os::unix::fs::PermissionsExt, process::{Command, Output}};

const LATE: [&str; 2] = [
    "py:z: the system’s reports of changes during Listing z came late (past 5 seconds); not kept, left to run: py:z/test_a.py::test_a. Repeat the same command.",
    "the system’s reports of changes during py:z/test_a.py::test_a came late (past 5 seconds); not kept, left to run: py:z/test_a.py::test_a. Repeat the same command.",
];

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
            "watch = true\nlevels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n", serde_json::to_string(&interpreter()).unwrap()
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
        let out = scratch_procs::git(top).args(["init", "-q", "-b", "main"]).output().unwrap();
        assert!(out.status.success(), "{label}: stdout={}\nstderr={}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let fixture = Self { repo, state, label };
        fixture.commit();
        let id = cjin_repo_git::open_repo(fixture.repo.path()).unwrap().id.expect("fixture repository has a commit");
        let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
        drop(cjin_store_db::open_store(fixture.state.path(), name, &id, ccsrv_db::OpenMode::Write).unwrap());
        fixture
    }

    fn write_test(&self, body: &str) {
        fs::write(self.repo.path().join("z/test_a.py"), format!("# codechi:test zut\n{body}\n")).unwrap();
    }

    fn commit(&self) {
        for args in [&["-c", "core.excludesfile=/dev/null", "add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "fixture"]] {
            let out = scratch_procs::git(self.repo.path()).args(args).output().unwrap();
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
    let last = stdout.lines().rfind(|line| !line.trim().is_empty()).unwrap_or_default();
    println!("{label}, unchanged run: exit={:?} last={last} edit made=false", out.status.code());
    let late = out.status.code() == Some(5) && LATE.contains(&last);
    assert!(late || out.status.code() == Some(0), "{label}: stdout={stdout}\nstderr={stderr}");
    if late {
        assert_eq!(stdout.lines().filter(|line| line.contains("came late")).collect::<Vec<_>>(), [last], "{label}: stdout={stdout}\nstderr={stderr}");
    }
    let id = cjin_repo_git::open_repo(f.repo.path()).unwrap().id.expect("fixture repository has a commit");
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
    assert_eq!(before.len(), usize::from(!late), "{label}: passes={before:?}\nstdout={stdout}\nstderr={stderr}");
    if !late {
        let rows = db.rows_of(test, &before[0].0).unwrap();
        assert!(rows.iter().any(|row| row.kind == cjin_rows::LIST && row.name == folder), "{label}: folder listing not traced; rows={rows:?}\nstdout={stdout}\nstderr={stderr}");
    }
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
    let (from_test, to_test) = (listed.clone(), edited.clone());
    let editor = std::thread::spawn(move || {
        let mut word = [0; 6];
        fs::File::open(&from_test).unwrap().read_exact(&mut word).unwrap();
        if word != *b"listed" {
            return false;
        }
        fs::write(&added, "x").unwrap();
        fs::remove_file(&added).unwrap();
        fs::write(&to_test, "edited").unwrap();
        true
    });
    let out = f.prove();
    let [mut cancel, _reader] = [&listed, &edited].map(|fifo| fs::OpenOptions::new().read(true).write(true).open(fifo).unwrap());
    cancel.write_all(b"cancel").unwrap();
    let edit_made = editor.join().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let last = stdout.lines().rfind(|line| !line.trim().is_empty()).unwrap_or_default();
    println!("{label}, changed run: exit={:?} last={last} edit made={edit_made}", out.status.code());
    assert_eq!(out.status.code(), Some(5), "{label}: stdout={stdout}\nstderr={stderr}");
    let changed = format!("{folder} changed while");
    let reason = if last == LATE[usize::from(edit_made)] {
        "came late"
    } else {
        assert!(edit_made && last.starts_with(&format!("{changed} {test} ran; tests left: {test} (1).")) && last.ends_with("Repeat the same command."),
            "{label}: stdout={stdout}\nstderr={stderr}");
        changed.as_str()
    };
    assert_eq!(stdout.lines().filter(|line| line.contains(reason)).collect::<Vec<_>>(), [last], "{label}: stdout={stdout}\nstderr={stderr}");
    assert_eq!(passes(&open()), before, "{label}: stdout={stdout}\nstderr={stderr}");
}
