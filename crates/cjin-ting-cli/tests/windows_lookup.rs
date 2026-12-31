// codechi:test zit
#![cfg(windows)]

use cjin_ting::{NotReady, Ting};
use cjin_ting_cli::CliTing;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

static LOCK: Mutex<()> = Mutex::new(());

struct Environment {
    path: Option<OsString>,
    cwd: PathBuf,
}

impl Environment {
    fn capture() -> Self {
        Self { path: std::env::var_os("PATH"), cwd: std::env::current_dir().unwrap() }
    }
}

impl Drop for Environment {
    fn drop(&mut self) {
        match &self.path {
            Some(path) => std::env::set_var("PATH", path),
            None => std::env::remove_var("PATH"),
        }
        let _ = std::env::set_current_dir(&self.cwd);
    }
}

fn set_path(paths: &[&Path]) {
    std::env::set_var("PATH", std::env::join_paths(paths.iter().map(|path| path.as_os_str())).unwrap());
}

fn copy_whoami(dir: &Path) {
    let source = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32").join("whoami.exe");
    std::fs::copy(source, dir.join("ccting.exe")).unwrap();
}

#[test]
fn a_ccting_exe_on_path_is_found() {
    let _lock = LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let _environment = Environment::capture();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    copy_whoami(&bin);
    set_path(&[&bin]);
    let answer = CliTing::new("ccting", dir.path()).ready();
    assert!(matches!(answer, Err(ref error) if *error != NotReady::Missing), "{answer:?}");
}

#[test]
fn a_cmd_shim_ahead_of_a_later_exe_is_the_one_run() {
    let _lock = LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let _environment = Environment::capture();
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    std::fs::write(first.join("ccting.cmd"), "@echo off\r\n@>\"%~dp0marker\" echo ran\r\n").unwrap();
    copy_whoami(&second);
    set_path(&[&first, &second]);
    let _ = CliTing::new("ccting", dir.path()).ready();
    assert!(first.join("marker").exists());
}

#[test]
fn a_ccting_only_in_the_cwd_is_not_found_and_answers_missing() {
    let _lock = LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let _environment = Environment::capture();
    let cwd = dir.path().join("cwd");
    std::fs::create_dir(&cwd).unwrap();
    copy_whoami(&cwd);
    std::env::set_current_dir(&cwd).unwrap();
    std::env::set_var("PATH", "");
    let ting = CliTing::new("ccting", dir.path());
    assert_eq!(ting.ready(), Err(NotReady::Missing));
    assert_eq!(ting.await_ready(Instant::now() + Duration::from_secs(5), &std::collections::BTreeSet::new()), Err(NotReady::Missing));
}

#[test]
fn a_top_with_a_space_and_an_ampersand_reaches_a_cmd_shim_whole() {
    let _lock = LOCK.lock().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let _environment = Environment::capture();
    let top = dir.path().join("a b&c");
    let bin = dir.path().join("bin");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&bin).unwrap();
    std::fs::write(
        bin.join("ccting.cmd"),
        concat!(
            "@echo off\r\n",
            "@if \"%~1\"==\"sync\" goto sync\r\n",
            "@if not \"%~1\"==\"status\" exit /b 9\r\n",
            "@setlocal EnableDelayedExpansion\r\n",
            "@set \"JSON_TOP=%~3\"\r\n",
            "@set \"JSON_TOP=!JSON_TOP:\\=\\\\!\"\r\n",
            "@if exist \"%~dp0got.txt\" goto ready\r\n",
            "@echo {\"initialized\":true,\"projectPath\":\"!JSON_TOP!\",\"version\":\"1.1.2\",\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":false,\"filesNeedingReindex\":0},\"pendingChanges\":{\"added\":1,\"modified\":0,\"removed\":0}}\r\n",
            "@exit /b 0\r\n",
            ":ready\r\n",
            "@echo {\"initialized\":true,\"projectPath\":\"!JSON_TOP!\",\"version\":\"1.1.2\",\"pendingChanges\":{\"added\":0,\"modified\":0,\"removed\":0},\"rebuildInProgress\":false,\"index\":{\"state\":\"complete\",\"reindexRecommended\":false,\"filesNeedingReindex\":0}}\r\n",
            "@exit /b 0\r\n",
            ":sync\r\n",
            "@setlocal EnableDelayedExpansion\r\n",
            "@set \"TOP=%~2\"\r\n",
            "@>\"%~dp0got.txt\" echo(!TOP!\r\n",
            "@exit /b 0\r\n",
        ),
    ).unwrap();
    set_path(&[&bin]);
    assert_eq!(CliTing::new("ccting", &top).await_ready(Instant::now() + Duration::from_secs(20), &std::collections::BTreeSet::new()), Ok(()));
    assert_eq!(std::fs::read_to_string(bin.join("got.txt")).unwrap().trim(), top.to_string_lossy());
}
