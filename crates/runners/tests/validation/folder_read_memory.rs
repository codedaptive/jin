#![cfg(unix)]

use super::peak_during::peak_during;
use super::support::{check, TempDir};
use checks::Kind;
use receipts::EntryContent;
use std::fs::{self, File};
use std::process::Command;

#[test]
fn folder_read_memory() {
    let dir = TempDir::new();
    let root = dir.path("");
    File::create(dir.path("big.bin")).unwrap().set_len(50 * 1024 * 1024).unwrap();
    fs::write(dir.path("small.txt"), b"small\n").unwrap();
    for args in [
        vec!["add", "."],
        vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
    ] {
        assert!(Command::new("git").args(args).current_dir(&root).status().unwrap().success());
    }

    let checks = vec![check(Kind::Command, None, &["true"]); 50];
    let (held, peak) = peak_during(|| {
        let folder = runners::cover::read_folder(&root).unwrap();
        checks.iter().map(|check| {
            let covered = runners::cover::covered_code_in(&folder, check).unwrap();
            covered.entries.iter().map(|entry| match &entry.content {
                EntryContent::File { bytes, .. } => bytes.len(),
                _ => 0,
            }).sum::<usize>()
        }).sum::<usize>()
    });

    eprintln!("50 checks: peak {peak} bytes, summed file bytes {held}");
    assert!(peak < 5 * 1024 * 1024, "50 checks peak: {peak} bytes; summed file bytes: {held}");
    assert!(held < 5 * 1024 * 1024, "50 checks summed file bytes: {held}; peak: {peak} bytes");
}
