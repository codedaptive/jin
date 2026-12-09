//! Spec s8: a path outside jj's sparse patterns that `@` deletes is absent even if its file is on disk, and still an
//! edit even with its committed bytes restored, where git sees no change to it.

use super::support::{check, require_jj, TempDir};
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
    require_jj();
    let check = check(Kind::Command, None, &["true"]);
    let mut failures = Vec::new();
    let rows = [
        ("off disk", None),
        ("different bytes on disk", Some("different bytes\n")),
        ("committed bytes on disk", Some("original\n")),
    ];
    for (case, on_disk) in rows {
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
        if let Some(bytes) = on_disk {
            // Later jj reads pass --ignore-working-copy, so they never snapshot this write: `@` still deletes it.
            fs::write(dir.path("plain.txt"), bytes).unwrap();
        }
        if on_disk == Some("original\n") {
            let status = Command::new("git").args(["status", "--porcelain", "--", "plain.txt"])
                .current_dir(&root).output().unwrap();
            assert!(status.status.success() && status.stdout.is_empty(), "{case}: git must see no change to plain.txt");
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
