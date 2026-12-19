// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

const TOLD: &str =
    "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn failing(read: &'static str, error: &str) -> Repo {
    let mut repo = Repo::new();
    repo.git_fails.insert(read, error.into());
    repo
}

#[test]
fn a_git_read_that_fails_after_a_stop_gives_the_stop_error() {
    let mut level_move = Repo::new();
    level_move.edit("a/src.py", "2");
    level_move.prove("zut", None, false, false).1.unwrap();
    level_move.edit("a/test_two.py", "2+x");
    level_move.git_fails.insert("blobs", cjin_runner::told_to_stop("declared_levels"));
    let mut edited = failing("blobs", &cjin_runner::told_to_stop("declaration_edits"));
    edited.edit("a/test_one.py", "2");
    let mut tracked = failing("files", &cjin_runner::told_to_stop("tracked_files"));
    tracked.sparse = vec!["b/src.py".into()];
    let mut placement = Repo::new();
    placement.edit("a/src.py", "2");
    placement.placement_error = Some(cjin_ting::TingError::Other(cjin_runner::told_to_stop("Ting placement")));
    let mut reach_note = Repo::new();
    reach_note.edit("a/src.py", "2");
    reach_note.notes.push(cjin_ting::Note { kind: "not-run".into(), detail: cjin_runner::told_to_stop("ccting reach") });
    let rows = [
        ("file_states", failing("file_states", &cjin_runner::told_to_stop("file_states")), "zut"),
        ("file_states_at", failing("file_states_at", &cjin_runner::told_to_stop("file_states_at")), "zut"),
        ("left_out_files", failing("left_out_files", &cjin_runner::told_to_stop("left_out_files")), "zut"),
        ("tracked_files", tracked, "zut"),
        ("declaration_edits", edited, "zut"),
        ("declared_levels", level_move, "zit"),
        ("Ting placement", placement, "zut"),
        ("ccting reach", reach_note, "zut"),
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
                    report.refusal.as_deref() == Some("py:b: b listing was stopped at the 360 s deadline, with every process it started.")
                } else {
                    report.refusal.is_none()
                },
            None => proved.as_ref().err().map(String::as_str) == Some(error),
        };
        if !matches {
            wrong.push(format!("{site}: {proved:?}; exit {}; refusal {:?}; findings {:?}", report.exit, report.refusal, report.findings));
        }
    }
    for (site, mut repo, level) in rows {
        repo.finish_count.store(0, std::sync::atomic::Ordering::SeqCst);
        repo.runner_note = Some("runner note".into());
        let (report, proved) = repo.prove(level, None, false, false);
        let expected = cjin_runner::told_to_stop(site);
        let stopped = report.findings.iter().any(|line| line == &expected || site == "ccting reach" && line.contains(&expected));
        if proved.is_err() || report.exit != 5 || !report.total_unknown || report.refusal.is_some()
            || !stopped || report.findings.iter().any(|line| line.starts_with("ting:"))
            || site == "ccting reach" && report.wide.is_some()
            || !report.findings.iter().any(|line| line == "runner note")
            || repo.finish_count.load(std::sync::atomic::Ordering::SeqCst) != 1
        {
            wrong.push(format!("{site}: {proved:?}; exit {}; unknown {}; refusal {:?}; wide {:?}; findings {:?}; finishes {}", report.exit, report.total_unknown, report.refusal, report.wide, report.findings, repo.finish_count.load(std::sync::atomic::Ordering::SeqCst)));
        }
    }
    for (site, repo, expected) in [
        ("file_states_at fault", failing("file_states_at", "git ls-tree: failed"), "4:git ls-tree: failed"),
    ] {
        let (_, proved) = repo.prove("zut", None, false, false);
        if proved.as_ref().err().map(String::as_str) != Some(expected) {
            wrong.push(format!("{site}: {proved:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn proven_finishes_a_pre_walk_stop() {
    let stopped = cjin_runner::told_to_stop("proven file_states");
    let (report, result) = failing("file_states", &stopped).proven("zut", None);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(report.exit, 5);
    assert!(report.findings.contains(&stopped), "{:?}", report.findings);
}
