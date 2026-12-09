//! Spec s8: a path outside jj's sparse patterns that `@` deletes is absent even if its file is on disk.

use super::support::{check, TempDir};
use checks::Kind;
use runners::Absence;
use std::fs;
use std::path::Path;
use std::process::Command;

const JJ_CONFIG: [&str; 6] = [
    "--config",
    "user.name=t",
    "--config",
    "user.email=t@example.invalid",
    "--config",
    "snapshot.auto-track=all()",
];

fn jj(dir: &Path, args: &[&str]) {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn a_path_deleted_in_at_outside_the_patterns_is_deleted_on_disk_or_not() {
    if !Command::new("jj").arg("--version").output().is_ok_and(|output| output.status.success()) {
        println!("skip: jj is not on PATH");
        return;
    }
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    for (case, on_disk) in [("on disk", true), ("off disk", false)] {
        let dir = TempDir::new();
        let root = dir.path("");
        jj(&root, &["git", "init", "--colocate"]);
        fs::create_dir(dir.path("keep")).unwrap();
        fs::write(dir.path("keep/k.txt"), "keep\n").unwrap();
        fs::write(dir.path("plain.txt"), "original\n").unwrap();
        fs::write(dir.path("other.txt"), "other\n").unwrap();
        jj(&root, &["commit", "-m", "initial"]);
        fs::remove_file(dir.path("plain.txt")).unwrap();
        // Sparse set records the deletion in `@` before changing the patterns.
        jj(&root, &["sparse", "set", "--clear", "--add", "keep"]);
        assert!(Command::new("git").args(["ls-files", "--error-unmatch", "plain.txt"])
            .current_dir(&root).output().unwrap().status.success(), "{case}: git must still track plain.txt");
        assert!(!dir.path("plain.txt").exists(), "{case}: deleted file must be off disk for the reference read");
        let reference = runners::cover::read_covered_code(&check, &root).unwrap();
        assert!(reference.entries.iter().all(|entry| entry.path != "plain.txt"), "{case}: reference includes deleted path");
        if on_disk {
            // No jj runs after this write; the file's bytes are not in `@`.
            fs::write(dir.path("plain.txt"), "different bytes\n").unwrap();
        }
        let absent = runners::absent_paths(&root).unwrap();
        let expected = vec![("other.txt".to_owned(), Absence::LeftOut), ("plain.txt".to_owned(), Absence::Deleted)];
        if absent != expected {
            failures.push(format!("{case}: absent_paths expected {expected:?}, got {absent:?}"));
        }
        let read = runners::cover::read_covered_code(&check, &root).unwrap();
        if read.hash != reference.hash || read.entries != reference.entries {
            failures.push(format!("{case}: expected {reference:?}, got {read:?}"));
        }
        let clean = runners::folder_clean(&root);
        if clean != Ok(false) {
            failures.push(format!("{case}: folder_clean expected Ok(false), got {clean:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
