// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

const STOPPED: &str =
    "a git read was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const TOLD: &str =
    "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn failing(read: &'static str, error: &str) -> Repo {
    let mut repo = Repo::new();
    repo.git_fails.insert(read, error.into());
    repo
}

#[test]
fn left_out_files_git_failure_is_a_git_tool_fault() {
    let repo = failing("left_out_files", "git ls-files failed");
    let (_, proved) = repo.prove("zut", None, false, false);
    assert_eq!(proved.unwrap_err(), "4:git ls-files failed\ntool fault: git; slower path: the same command once git answers");
}

#[test]
fn a_told_stop_during_a_listing_ends_prove_as_the_stop() {
    let told = "b listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (name, earlier, exit, refusal, listed) in [
        ("stop alone", "", 5, None, vec!["py:b"]),
        ("fault before stop", "faulting", 4, Some("py:a: a listing was stopped at the 360 s deadline, with every process it started.\n\
            tool fault: listing-timeout; slower path: a longer [limits] build"), vec!["py:a", "py:b"]),
        ("fatal before stop", "broken", 4, Some("a does not compile\n\
            tool fault: internal; slower path: the tests run by their own tool, without Jin"), vec!["py:a", "py:b"]),
        ("pending before stop", "failing", 5, None, vec!["py:a", "py:b"]),
    ] {
        let mut repo = Repo::new();
        repo.edit("b/src.py", "2");
        repo.stopping.push("py:b".into());
        if !earlier.is_empty() {
            repo.edit("a/src.py", "2");
        }
        match earlier {
            "faulting" => repo.faulting.push("py:a".into()),
            "broken" => repo.broken.push("py:a".into()),
            "failing" => repo.failing.push("py:a".into()),
            _ => {}
        }
        if earlier == "failing" {
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
            cjin_store::Inventories::save_inventory(&repo.store, "py:a", "old", &rows, &[stand_ins::id("a/test_old.py")], &[]).unwrap();
        }
        let (report, proved) = repo.prove("zut", None, false, false);
        assert_eq!(*repo.listed.lock().unwrap(), listed, "{name}");
        assert!(proved.is_ok(), "{name}: {proved:?}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.refusal.as_deref(), refusal, "{name}");
        assert_eq!(report.findings.iter().filter(|line| line.as_str() == told).count(), 1, "{name}: {:?}", report.findings);
        assert!(report.findings.iter().all(|line| !line.starts_with("py:b:")), "{name}: {:?}", report.findings);
        if earlier == "failing" {
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a cannot be listed").count(), 1, "{name}: {:?}", report.findings);
            assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["py:a/test_old.py::test_old"], "{name}");
        }
    }
    let test = stand_ins::id("a/test_old.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
    let mut repo = Repo::new();
    repo.broken.push("py:a".into());
    repo.stopping.push("py:b".into());
    cjin_store::Inventories::save_inventory(&repo.store, "py:a", "old", &rows, std::slice::from_ref(&test), &[]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    let error = proved.err().unwrap_or_default();
    assert!(error.starts_with("1:py:a/test_old.py::test_old tests a/test_old.py, which no longer exists."), "gone test before stop: {error}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a does not compile").count(), 1, "gone test before stop: {:?}", report.findings);
}

#[test]
fn a_git_read_that_fails_after_a_stop_gives_the_stop_error() {
    let mut level_move = Repo::new();
    level_move.edit("a/src.py", "2");
    level_move.prove("zut", None, false, false).1.unwrap();
    level_move.edit("a/test_two.py", "2+x");
    level_move.git_fails.insert("blobs", STOPPED.into());
    let mut edited = failing("blobs", STOPPED);
    edited.edit("a/test_one.py", "2");
    let mut tracked = failing("files", STOPPED);
    tracked.sparse = vec!["b/src.py".into()];
    let rows = [
        ("scope file_states", failing("file_states", STOPPED), "zut", STOPPED),
        ("scope file_states_at", failing("file_states_at", STOPPED), "zut", STOPPED),
        ("scope left_out_files", failing("left_out_files", STOPPED), "zut", STOPPED),
        ("tracked_files", tracked, "zut", STOPPED),
        ("declaration_edits", edited, "zut", STOPPED),
        ("declared_levels", level_move, "zit", STOPPED),
    ];
    let mut wrong = Vec::new();
    for (site, error, fault, exit) in [
        ("walk stop", TOLD, false, Some(5)),
        ("walk stop after listing fault", TOLD, true, Some(4)),
        ("walk other error", "4:cannot determine the test file", false, None),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        repo.file_of_error = Some(error.into());
        let (report, proved) = repo.prove("zut", None, false, false);
        let matches = match exit {
            Some(exit) => proved.is_ok() && report.exit == exit
                && report.findings.iter().any(|line| line == error)
                && if fault {
                    report.refusal.as_deref() == Some("py:b: b listing was stopped at the 360 s deadline, with every process it started.\n\
                        tool fault: listing-timeout; slower path: a longer [limits] build")
                } else {
                    report.refusal.is_none()
                },
            None => proved.as_ref().err().map(String::as_str) == Some(error),
        };
        if !matches {
            wrong.push(format!("{site}: {proved:?}; exit {}; refusal {:?}; findings {:?}", report.exit, report.refusal, report.findings));
        }
    }
    cjin_runner::request_stop();
    for (site, repo, level, expected) in rows {
        let (report, proved) = repo.prove(level, None, false, false);
        let error = proved.err();
        if error.as_deref() != Some(expected) {
            wrong.push(format!("{site}: {error:?}; {}", report.text()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
