#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

use super::run_verb_support_tests::snapshot;
use super::scratch_repo::Scratch;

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
            assert!(snapshot(&repo.0.join("validation/jin")).is_empty(), "{name}: receipt was written");
            assert!(snapshot(&repo.0.join(".jin/logs")).is_empty(), "{name}: log was written");
            assert!(!repo.0.join("ran-marker").exists(), "{name}: check ran");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "outside input cases failed: {failures:?}");
}
