// codechi:test zit
#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use cjin_under_test::cjin_under_test;
use scratch_ting::ScratchTing;
use serde_json::Value;
use std::{fs, path::{Path, PathBuf}, process::Command};
use tempfile::TempDir;

struct Fixture {
    repo: TempDir,
    home: TempDir,
    xdg: TempDir,
    ting: ScratchTing,
}

impl Fixture {
    fn new() -> Self {
        let repo = tempfile::tempdir().unwrap();
        for args in [&["init", "-q"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "--allow-empty", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(repo.path()).args(args).status().unwrap().success());
        }
        Self { repo, home: tempfile::tempdir().unwrap(), xdg: tempfile::tempdir().unwrap(), ting: ScratchTing::new() }
    }

    fn command(&self) -> Command {
        let mut cmd = cjin_under_test(&self.ting.cjin());
        cmd.current_dir(self.repo.path()).env("HOME", self.home.path()).env("XDG_STATE_HOME", self.xdg.path())
            .env("CCTING_STATE_DIR", self.xdg.path().join("ting-state"));
        cmd
    }

    fn log(&self) -> PathBuf {
        self.home.path().join(".local/state/code-chi/tool-faults.log")
    }
}

fn one_line(path: &Path) -> (String, Value) {
    assert!(path.is_file(), "fault log {} does not exist", path.display());
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text}");
    let value = serde_json::from_str(lines[0]).unwrap();
    (lines[0].to_owned(), value)
}

#[test]
fn usage_fault_is_logged_under_home() {
    let fixture = Fixture::new();
    let version = fixture.command().arg("--version").output().unwrap();
    assert_eq!(version.status.code(), Some(0), "{version:?}");
    let version = String::from_utf8(version.stdout).unwrap();
    let version = version.trim().strip_prefix("cjin ").unwrap();
    let out = fixture.command().args(["prove", "--level"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let (line, value) = one_line(&fixture.log());
    let keys = ["time", "tool", "version", "reason", "folder", "minutes_lost"];
    let positions: Vec<_> = keys.iter().map(|key| line.find(&format!("\"{key}\":")).unwrap()).collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{line}");
    assert_eq!(value.as_object().unwrap().len(), keys.len(), "{line}");
    let time = value["time"].as_str().unwrap().as_bytes();
    assert_eq!(time.len(), 20);
    for (i, byte) in time.iter().enumerate() {
        match i {
            4 | 7 => assert_eq!(*byte, b'-'),
            10 => assert_eq!(*byte, b'T'),
            13 | 16 => assert_eq!(*byte, b':'),
            19 => assert_eq!(*byte, b'Z'),
            _ => assert!(byte.is_ascii_digit()),
        }
    }
    assert_eq!(value["tool"], "ccjin");
    assert_eq!(value["version"], version);
    assert_eq!(value["reason"], "usage");
    assert_eq!(Path::new(value["folder"].as_str().unwrap()).canonicalize().unwrap(), fixture.repo.path().canonicalize().unwrap());
    assert!(value["minutes_lost"].as_f64().is_some_and(|n| n >= 0.0));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(fixture.log()).unwrap().permissions().mode() & 0o777, 0o600);
    }
    assert_eq!(fs::read_dir(fixture.xdg.path()).unwrap().count(), 0);
}

#[test]
fn help_does_not_create_a_fault_log() {
    let fixture = Fixture::new();
    let out = fixture.command().arg("--help").output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!fixture.log().exists());
}

#[test]
fn unwritable_fault_log_is_said_once_without_changing_exit() {
    let fixture = Fixture::new();
    let parent = fixture.log().parent().unwrap().to_path_buf();
    fs::create_dir_all(parent.parent().unwrap()).unwrap();
    fs::write(parent, "not a directory").unwrap();
    let out = fixture.command().args(["prove", "--level"]).output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.matches(fixture.log().to_str().unwrap()).count(), 1, "{stderr}");
}

#[test]
fn unready_ting_makes_a_wide_run_and_is_logged_once() {
    let fixture = Fixture::new();
    fs::write(fixture.repo.path().join("jin.toml"), "levels=['zut']\n").unwrap();
    fs::write(fixture.ting.wrapper(), "#!/bin/sh\ncase \"$1\" in\n status) echo '{\"initialized\":false}' ;;\n checkpoint) echo '{\"fresh\":true,\"pending\":0}' ;;\n --version) echo '1.0.1 (fixture)' ;;\n tests) echo '{\"tests\":[]}' ;;\n *) echo 'Ting not initialized in fixture' >&2; exit 1 ;;\nesac\n").unwrap();
    let out = fixture.command().args(["prove", "--level", "zut", "--json"]).output().unwrap();
    let report: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(report["wide"], "full set, Ting not used: Ting has no index of this folder: run ccting init", "{report}");
    let (_, value) = one_line(&fixture.log());
    assert_eq!(value["tool"], "ccting");
    assert_eq!(value["reason"], "ting-not-ready");
    assert_eq!(value["version"], "unknown");
}
