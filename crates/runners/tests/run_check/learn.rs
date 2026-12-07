use std::fs;
#[cfg(target_os = "macos")]
use std::process::Command;
#[cfg(target_os = "macos")]
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "macos")]
use checks::Cover;
use checks::Kind;
use runners::{learn_check, Watch};

use super::support::{check, TempDir};
#[cfg(target_os = "macos")]
use super::support::{junit_check, FAILING_XML, PASSING_XML};

#[test]
fn learn_never_started_skips_folder_read() {
    let name = format!("jin-learn-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
    let path = std::env::temp_dir().join(name);
    fs::create_dir(&path).unwrap();
    let dir = TempDir(path);
    fs::create_dir(dir.path("")).unwrap();
    fs::create_dir(dir.outside("scratch")).unwrap();
    let check = check(Kind::Command, None, &["true"]);
    let result = learn_check(&check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &Watch::default());
    assert!(result.run.report.is_none());
    assert!(result.left_out.is_empty());
    assert!(result.ignored.is_empty());
    assert_eq!(result.read_error, None);
}

#[test]
#[cfg(target_os = "macos")]
fn learn_moves_earlier_results_to_store() {
    let dir = TempDir::new();
    fs::write(dir.path("results.xml"), FAILING_XML).unwrap();
    fs::write(dir.path("fixture.xml"), PASSING_XML).unwrap();
    let check = junit_check("cp fixture.xml results.xml", "copy /Y fixture.xml results.xml >nul");

    let result = learn_check(&check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &Watch::default());
    assert_eq!(result.run.outcome.verdict, receipts::Verdict::Proven, "{}", result.run.outcome.reason);
    let store = dir.path(".jin/moved-results");
    assert!(store.is_dir(), "moved-results store is missing");
    let folders: Vec<_> = fs::read_dir(store).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.is_dir()).collect();
    assert_eq!(folders.len(), 1);
    assert_eq!(fs::read_to_string(folders[0].join("results.xml")).unwrap(), FAILING_XML);
    assert_eq!(result.run.moved_results, Some(folders[0].join("results.xml")));
}

#[test]
#[ignore = "helper, not a test: learn_reports_reads_outside_cover_and_honors_also starts it with JIN_LEARN_HELPER set"]
fn helper_reads_fixture() {
    if std::env::var_os("JIN_LEARN_HELPER").is_some() {
        fs::read("fixtures/data.txt").unwrap();
    }
}

#[test]
#[cfg(target_os = "macos")]
fn learn_reports_reads_outside_cover_and_honors_also() {
    for (also, expected) in [(false, vec!["fixtures/data.txt"]), (true, vec![])] {
        let dir = TempDir::new();
        fs::create_dir_all(dir.path("src")).unwrap();
        fs::create_dir_all(dir.path("fixtures")).unwrap();
        for path in ["src/lib.rs", "fixtures/data.txt", "fixtures/other.txt"] {
            fs::write(dir.path(path), "fixture").unwrap();
        }
        assert!(Command::new("git").args(["add", "--", "src/lib.rs", "fixtures/data.txt", "fixtures/other.txt"])
            .current_dir(dir.path("")).status().unwrap().success());
        let program = std::env::current_exe().unwrap();
        let program_arg = program.to_str().unwrap();
        let mut check = check(Kind::Command, None, &[
            program_arg, "--ignored", "--exact", "learn::helper_reads_fixture", "--nocapture", "--test-threads=1",
        ]);
        check.cover = Cover::Paths(vec!["src".into()]);
        check.env.insert("JIN_LEARN_HELPER".into(), "1".into());
        if also {
            check.also = vec!["fixtures/data.txt".into()];
        }
        let watch = Watch {
            hang_window: Watch::default().hang_window,
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        let result = learn_check(&check, &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch);
        assert_eq!(result.run.outcome.verdict, receipts::Verdict::Proven, "also={also}");
        assert_eq!(result.left_out, expected, "also={also}");
        assert!(result.ignored.is_empty(), "also={also}: {:?}", result.ignored);
        assert!(result.unseen.is_empty(), "also={also}: {:?}", result.unseen);
        assert_eq!(result.read_error, None, "also={also}");
    }
}
