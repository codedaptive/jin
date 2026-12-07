#![cfg(unix)]

use super::peak_during::peak_during;
use super::support::{check, TempDir};
use ccvcslib::Vcs;
use checks::Kind;
use receipts::EntryContent;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::process::Command;

#[test]
fn folder_read_fallback_memory() {
    let dir = TempDir::new();
    let root = dir.path("");
    File::create(dir.path("big.bin")).unwrap().set_len(50 * 1024 * 1024).unwrap();
    fs::write(dir.path("small.txt"), b"small\n").unwrap();
    fs::write(dir.path("Cargo.toml"), b"[package]\nname = \"example\"\nversion = \"0.1.0\"\n").unwrap();
    for args in [
        vec!["add", "."],
        vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
    ] {
        assert!(Command::new("git").args(args).current_dir(&root).status().unwrap().success());
    }
    symlink("missing-target", dir.path("dangling")).unwrap();
    assert!(ccvcslib::GitVcs::default().uncommitted_paths(&root).is_err());

    let output = Command::new("git").args(["hash-object", "big.bin"]).current_dir(&root).output().unwrap();
    assert!(output.status.success());
    let blob_id = String::from_utf8(output.stdout).unwrap();
    let checks = vec![check(Kind::Command, None, &["true"]); 50];
    let ((held, covered), peak) = peak_during(|| {
        let folder = runners::cover::read_folder(&root).unwrap();
        let mut held = 0;
        let mut last = None;
        for check in &checks {
            let covered = runners::cover::covered_code_in(&folder, check).unwrap();
            held += covered.entries.iter().map(|entry| match &entry.content {
                EntryContent::File { bytes, .. } => bytes.len(),
                _ => 0,
            }).sum::<usize>();
            last = Some(covered);
        }
        (held, last.unwrap())
    });

    eprintln!("50 checks: peak {peak} bytes, summed file bytes {held}");
    assert!(peak < 5 * 1024 * 1024, "50 checks peak: {peak} bytes; summed file bytes: {held}");
    assert!(held < 5 * 1024 * 1024, "50 checks summed file bytes: {held}; peak: {peak} bytes");
    let big = covered.entries.iter().find(|entry| entry.path == "big.bin").unwrap();
    assert!(matches!(&big.content, EntryContent::File { id: Some(id), bytes, .. }
        if id == blob_id.trim() && bytes.is_empty()));
    let manifest = covered.entries.iter().find(|entry| entry.path == "Cargo.toml").unwrap();
    assert!(matches!(&manifest.content, EntryContent::File { id: Some(_), bytes, .. }
        if bytes == b"[package]\nname = \"example\"\nversion = \"0.1.0\"\n"));
}
