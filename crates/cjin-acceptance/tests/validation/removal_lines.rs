// codechi:test validation
#![cfg(target_os = "macos")]

use super::{fixture::checked, report, Python, Repo};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct HeldFiles(PathBuf);

impl HeldFiles {
    fn new(repo: &Repo, during_listing: bool) -> Self {
        let log = repo.root.parent().unwrap().join("held-files");
        let call = if during_listing { "hold()\n\ndef test_hold(): pass" } else { "def test_hold():\n    hold()" };
        repo.write("input", "first");
        repo.write("suite/test_hold.py", &format!(r#"import os, subprocess
from pathlib import Path

def hold():
    f = Path(os.environ['TMPDIR']) / 'held' / 'f'
    f.parent.mkdir()
    f.write_text(Path('input').read_text())
    with open({log:?}, 'a') as record:
        print(f, file=record)
    subprocess.run(['chflags', 'uchg', str(f)], check=True)

{call}
"#));
        Self(log)
    }

    fn check<'a>(&self, lines: impl Iterator<Item = &'a str>, prefix: &str) {
        let files = fs::read_to_string(&self.0).unwrap();
        let reason = std::io::Error::from_raw_os_error(1);
        let mut expected: Vec<_> = files
            .lines()
            .map(|f| Path::new(f).parent().unwrap().parent().unwrap())
            .map(|home| format!("{prefix}could not remove {}: {reason}", home.display()))
            .collect();
        expected.sort();
        expected.dedup();
        let mut removals: Vec<_> = lines.filter(|line| line.contains("could not remove ")).collect();
        removals.sort();
        assert_eq!(removals, expected);
    }
}

impl Drop for HeldFiles {
    fn drop(&mut self) {
        for file in fs::read_to_string(&self.0).unwrap_or_default().lines() {
            let _ = Command::new("chflags").arg("nouchg").arg(file).status();
            let _ = fs::remove_file(file);
            let held = Path::new(file).parent().unwrap();
            let _ = fs::remove_dir(held);
            let _ = fs::remove_dir(held.parent().unwrap());
        }
    }
}

#[test]
fn prove_reports_each_failed_removal_once_without_changing_the_result() {
    let repo = Python.repo();
    let held = HeldFiles::new(&repo, false);
    repo.commit();
    let text = repo.text(&["prove", "--full", "--because", "first proof"], 0);
    held.check(text.lines(), "finding: ");

    repo.write("input", "second");
    let json = repo.full(0);
    report::counts(&json, 1);
    held.check(json["findings"].as_array().unwrap().iter().filter_map(|v| v.as_str()), "");
}

#[test]
fn init_reports_a_failed_scratch_removal_on_stdout_not_a_listing_fault() {
    let repo = Python.repo();
    let held = HeldFiles::new(&repo, true);
    repo.commit();
    repo.index();
    let output = repo.cjin(&["init"]).output().unwrap();
    held.check(String::from_utf8_lossy(&output.stdout).lines(), "finding: ");
    assert!(!String::from_utf8_lossy(&output.stderr).contains("could not remove"));
    let text = checked(output, 0);
    assert!(!text.contains("listing-incomplete"), "{text}");
}

#[test]
fn read_only_calls_do_not_repeat_a_removal_finding() {
    let repo = Python.repo();
    let held = HeldFiles::new(&repo, true);
    repo.record(1);
    let files = fs::read_to_string(&held.0).unwrap();
    assert!(!files.is_empty() && files.lines().all(|file| Path::new(file).exists()), "{files}");
    for args in [&["prove", "--plan"][..], &["proven"], &["tests-for", "input"]] {
        for json in [false, true] {
            let mut cmd = repo.cjin(args);
            if json {
                cmd.arg("--json");
            }
            let output = cmd.output().unwrap();
            if json && args[0] == "tests-for" {
                let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert!(result.get("findings").is_none(), "{result}");
            }
            let text = checked(output, 0);
            assert!(!text.contains("could not remove"), "{cmd:?}: {text}");
        }
    }
}
