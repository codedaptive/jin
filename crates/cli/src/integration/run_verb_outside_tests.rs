#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

use super::run_verb_support_tests::snapshot;
use super::scratch_repo::Scratch;

fn assert_run(repo: &Scratch, args: &[&str], expected: &[(&str, bool)]) {
    let (code, out, err) = repo.run(args);
    assert_eq!(code, 0, "{out} {err}");
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    let checks = value["checks"].as_array().unwrap();
    assert_eq!(checks.len(), expected.len(), "{out} {err}");
    for (check, (id, answered)) in checks.iter().zip(expected) {
        assert_eq!(check["id"], *id, "{out} {err}");
        assert_eq!(check["verdict"], "proven", "{out} {err}");
        assert_eq!(check["answered"], *answered, "check {id}: {out} {err}");
    }
}

// An unchanged outside input lets the receipt answer.
#[test]
fn run_answers_from_receipt_with_unchanged_outside_input() {
    let repo = Scratch::repo();
    let outside = Scratch::new();
    outside.write("input", "initial\n");
    let path = outside.0.join("input");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"true\"]\noutside = [{:?}]\n",
        path.to_str().unwrap()
    ));
    repo.commit("outside receipt fixture");
    assert_run(&repo, &["run", "demo", "--json"], &[("demo", false)]);
    assert_run(&repo, &["run", "demo", "--json"], &[("demo", true)]);
}

// A later check sees and records the outside state changed by an earlier check.
#[test]
fn run_later_check_records_outside_changed_by_earlier_check() {
    let repo = Scratch::repo();
    let outside = Scratch::new();
    outside.write("input", "initial\n");
    let path = outside.0.join("input");
    let path = path.to_str().unwrap();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"a\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", 'echo changed >> \"$1\"', \"sh\", {path:?}]\noutside = [{path:?}]\n\
         [[check]]\nid = \"b\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"true\"]\noutside = [{path:?}]\n"
    ));
    repo.commit("shared outside fixture");
    assert_run(&repo, &["run", "--json"], &[("a", false), ("b", false)]);
    assert_run(&repo, &["run", "--json"], &[("a", false), ("b", false)]);
    assert_run(&repo, &["run", "b", "--json"], &[("b", true)]);
}

// A running check records the state after a command invalidates a shared read.
#[test]
fn run_records_outside_read_after_an_answer_and_an_intervening_command() {
    let repo = Scratch::repo();
    let outside = Scratch::new();
    outside.write("input", "initial\n");
    let path = outside.0.join("input");
    let path = path.to_str().unwrap();
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"x\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"true\"]\noutside = [{path:?}]\n\
         [[check]]\nid = \"w\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", 'echo changed >> \"$1\"', \"sh\", {path:?}]\nfresh = true\n\
         [[check]]\nid = \"y\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"true\"]\noutside = [{path:?}]\n"
    ));
    repo.commit("intervening command fixture");
    assert_run(&repo, &["run", "x", "y", "--json"], &[("x", false), ("y", false)]);
    assert_run(&repo, &["run", "--json"], &[("x", true), ("w", false), ("y", false)]);
    assert_run(&repo, &["run", "y", "--json"], &[("y", true)]);
}

struct RestorePermissions(PathBuf);

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o600));
    }
}

#[test]
fn run_with_unreadable_outside_input_is_broken_without_evidence() {
    let mut failures = Vec::new();
    for (name, mode_zero) in [("a target whose mode is 0o000", true), ("a link that loops", false)] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let outside = Scratch::new();
            let target = outside.0.join("target");
            let _restore = if mode_zero {
                outside.write("target", "unreadable");
                let restore = RestorePermissions(target.clone());
                fs::set_permissions(&target, fs::Permissions::from_mode(0o000)).unwrap();
                Some(restore)
            } else {
                symlink("other", &target).unwrap();
                symlink("target", outside.0.join("other")).unwrap();
                None
            };
            if mode_zero {
                assert!(fs::read(&target).is_err(), "{name}: this row needs a user that file modes bind; root reads a 0o000 file");
            }
            let entry = target.to_str().unwrap();
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"touch ran-marker\"]\noutside = [{entry:?}]\n"
            ));
            repo.commit("outside input fixture");
            let (_, out, err) = repo.run(&["run", "demo", "--json"]);
            let answer: serde_json::Value = serde_json::from_str(&out)
                .unwrap_or_else(|error| panic!("{name}: {error}: {out} {err}"));
            assert_eq!(answer["checks"][0]["verdict"], "broken", "{name}: {out} {err}");
            let reason = answer["checks"][0]["reason"].as_str().unwrap_or_else(|| panic!("{name}: {out} {err}"));
            assert!(reason.contains("could not read"), "{name}: {reason}");
            assert!(reason.contains(entry), "{name}: {reason}");
            let (code, out, err) = repo.run(&["run", "demo"]);
            assert_eq!(code, 5, "{name}: {out} {err}");
            let line = out.lines().find(|l| l.starts_with("demo ")).unwrap_or_else(|| panic!("{name}: {out} {err}"));
            assert_eq!(line.split("  ").nth(2), Some("broken"), "{name}: {line}");
            assert!(out.contains("could not read"), "{name}: {out}");
            assert!(out.contains(entry), "{name}: {out}");
            assert!(snapshot(&repo.0.join("validation/jin")).is_empty(), "{name}: receipt was written");
            assert!(snapshot(&repo.0.join(".jin/logs")).is_empty(), "{name}: log was written");
            assert!(!repo.0.join("ran-marker").exists(), "{name}: check ran");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "outside input cases failed: {failures:?}");
}
