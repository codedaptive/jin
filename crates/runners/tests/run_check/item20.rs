use super::support::{junit_check, TempDir, PASSING_XML};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn moved_folder(dir: &TempDir) -> PathBuf {
    let store = dir.path(".jin/moved-results");
    assert!(store.is_dir(), "moved-results store is missing");
    let folders: Vec<_> = fs::read_dir(store).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir()).collect();
    assert_eq!(folders.len(), 1);
    folders[0].clone()
}

#[test]
fn stale_results_are_moved_to_store_and_missing_new_results_break_the_run() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), PASSING_XML).unwrap();
    let check = junit_check("true", "exit 0");

    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    let result = dir.run(&check);
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
    assert_eq!(result.outcome.verdict, Verdict::Broken, "{}", result.outcome.reason);
    assert!(!dir.path("results.xml").exists());
    let folder = moved_folder(&dir);
    let millis: u128 = folder.file_name().unwrap().to_str().unwrap().parse().unwrap();
    assert!((before..=after).contains(&millis));
    assert_eq!(fs::read_to_string(folder.join("results.xml")).unwrap(), PASSING_XML);
    assert_eq!(result.moved_results, Some(folder.join("results.xml")));
    assert_eq!(fs::read_to_string(dir.path(".jin/moved-results/.gitignore")).unwrap(), "*\n");
    assert_eq!(fs::read_dir(dir.path(".jin/moved-results")).unwrap().count(), 2);
    assert!(fs::read_dir(dir.outside("scratch")).unwrap()
        .all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with("before-run-")));
}

#[test]
fn identical_fresh_results_are_read_and_proven() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), PASSING_XML).unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run(&check);
    // The moved file under .jin must not change the covered code's key.
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(moved_folder(&dir).join("results.xml").is_file());
    assert_eq!(result.code_before, result.code_after);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "passes_again");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), PASSING_XML);
}
