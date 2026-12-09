use super::support::{check, junit_check, shell, TempDir, FAILING_XML, PASSING_XML};
use checks::Kind;
use receipts::Verdict;
use runners::{RunOptions, TestOutcome};
use std::fs;

#[test]
fn failing_junit_results_give_failed_with_the_named_entry() {
    let dir = TempDir::new();
    fs::write(dir.path("fixture.xml"), FAILING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Failed, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "fails_now");
    assert_eq!(result.entries[0].outcome, TestOutcome::Failed);
    assert_eq!(result.moved_results, None);
}

#[test]
fn junit_unreadable_text_and_malformed_xml_keep_distinct_outcomes() {
    for (name, contents, reason, exact, has_results_file) in [
        (
            "invalid UTF-8",
            &b"<testsuite><a> \xff"[..],
            "could not read the results file results.xml: stream did not contain valid UTF-8",
            true,
            false,
        ),
        (
            "malformed XML",
            &b"<testsuite><a></testsuite>"[..],
            "mismatched close </testsuite> for <a> at byte 14",
            false,
            true,
        ),
    ] {
        let dir = TempDir::new();
        fs::write(dir.path("fixture.xml"), contents).unwrap();
        let check = junit_check("cp fixture.xml results.xml", "copy /Y /B fixture.xml results.xml >nul");
        let result = dir.run(&check);

        assert_eq!(result.outcome.verdict, Verdict::Broken, "{name}: {}", result.outcome.reason);
        assert_eq!(result.outcome.exit_code, Some(0), "{name}");
        if exact {
            assert_eq!(result.outcome.reason, reason, "{name}");
        } else {
            assert!(result.outcome.reason.starts_with(reason), "{name}: {}", result.outcome.reason);
        }
        assert_eq!(result.results_file.is_some(), has_results_file, "{name}");
    }
}

#[test]
fn command_runs_in_the_check_files_folder() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path(".gitignore"), "sub/marker\n").unwrap();
    let mut check = check(Kind::Command, None, &shell("echo here > marker", "echo here>marker"));
    check.file = "sub/jin.toml".into();

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(result.entries.is_empty());
    // cmd ends the line it echoes with CRLF.
    let written = if cfg!(windows) { "here\r\n" } else { "here\n" };
    assert_eq!(fs::read_to_string(dir.path("sub/marker")).unwrap(), written);
    assert!(!dir.path("marker").exists());
}

#[test]
fn subfolder_junit_moves_only_its_repository_relative_results() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path("sub/out")).unwrap();
    fs::write(dir.path("sub/fixture.xml"), PASSING_XML).unwrap();
    fs::write(dir.path("sub/out/results.xml"), FAILING_XML).unwrap();
    fs::write(dir.path("results.xml"), "root results\n").unwrap();
    let mut check = junit_check("cp fixture.xml out/results.xml", "copy /Y fixture.xml out\\results.xml >nul");
    check.file = "sub/jin.toml".into();
    check.results = Some("sub/out/results.xml".into());

    let result = dir.run(&check);
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(result.entries[0].name, "passes_again");
    assert_eq!(result.entries[0].outcome, TestOutcome::Passed);
    let store = dir.path(".jin/moved-results");
    assert!(store.is_dir(), "moved-results store is missing");
    let folders: Vec<_> = fs::read_dir(store).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir()).collect();
    assert_eq!(folders.len(), 1);
    assert_eq!(fs::read_to_string(folders[0].join("results.xml")).unwrap(), FAILING_XML);
    assert_eq!(result.moved_results, Some(folders[0].join("results.xml")));
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), "root results\n");
}

#[test]
fn sealed_run_leaves_earlier_results_in_the_repository() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), FAILING_XML).unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = dir.run_with(&check, &RunOptions { sealed: true, ..RunOptions::default() });
    assert_eq!(result.outcome.verdict, Verdict::Proven, "{}", result.outcome.reason);
    assert!(!dir.path(".jin/moved-results").exists());
    assert_eq!(result.moved_results, None);
    assert_eq!(fs::read_to_string(dir.path("results.xml")).unwrap(), FAILING_XML);
}
