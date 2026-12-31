// codechi:test rit
mod stand_ins;
use cjin_runner::{RunFault, StopKind};
use stand_ins::Repo;

const REFUSED: &str = "a git read was not started, because Jin was told to stop; it runs again on the next call.";
const TOLD: &str =
    "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn refused() -> RunFault {
    RunFault::Stopped(StopKind::Refused, REFUSED.into())
}

fn failing(read: &'static str) -> Repo {
    let mut repo = Repo::new();
    repo.git_fails.insert(read, refused());
    repo
}

fn check_placement_failure(wrong: &mut Vec<String>) {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.file_of_error = Some(RunFault::Failed("4:cannot determine the test file".into()));
    let (report, progress, result) = repo.prove_carried("zut", Some("a"), false, false);
    let matches = result.is_ok() && report.exit == 4
        && report.faults.iter().any(|fault| fault.reason == "listing-incomplete")
        && report.refusal.as_deref().is_some_and(|cause| {
            cause.contains(&stand_ins::id("a/test_one.py")) && cause.contains("cannot determine the test file")
        })
        && (progress.launched, progress.listings_saved) == (0, 0);
    if !matches {
        wrong.push(format!("walk other error: {result:?}; {progress:?}; {}", report.text()));
    }
}

#[test]
fn a_git_read_that_fails_after_a_stop_gives_the_stop_error() {
    let mut level_move = Repo::new();
    level_move.edit("a/src.py", "2");
    level_move.prove("zut", None, false, false).1.unwrap();
    level_move.edit("a/test_two.py", "2+x");
    level_move.git_fails.insert("blobs", refused());
    let mut edited = failing("blobs");
    edited.edit("a/test_one.py", "2");
    let mut tracked = failing("files");
    tracked.sparse = vec!["b/src.py".into()];
    let rows = [
        ("scope file_states", failing("file_states"), "zut", false),
        ("scope file_states_at", failing("file_states_at"), "zut", false),
        ("scope left_out_files", failing("left_out_files"), "zut", true),
        ("tracked_files", tracked, "zut", true),
        ("declaration_edits", edited, "zut", false),
        ("declared_levels", level_move, "zit", false),
    ];
    let mut wrong = Vec::new();
    for (site, prior_timeout, exit) in [
        ("walk stop", false, 5),
        ("walk stop after listing fault", true, 4),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        let error = RunFault::Stopped(StopKind::Ended, TOLD.into());
        if prior_timeout {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
            repo.file_of_error_after_listing = Some(("py:b".into(), stand_ins::id("a/test_one.py"), error));
        } else {
            repo.file_of_error = Some(error);
        }
        let (report, proved) = repo.prove("zut", None, false, false);
        let matches = proved.is_ok() && report.exit == exit
            && report.findings.iter().any(|line| line == TOLD)
            && if prior_timeout {
                report.refusal.as_deref() == Some("py:b: b listing was stopped at the 360 s deadline, with every process it started.\n\
                    tool fault: listing-timeout; slower path: a longer [limits] build")
            } else {
                report.refusal.is_none()
            };
        if !matches {
            wrong.push(format!("{site}: {proved:?}; exit {}; refusal {:?}; findings {:?}", report.exit, report.refusal, report.findings));
        }
    }
    check_placement_failure(&mut wrong);
    cjin_runner::request_stop();
    for (site, repo, level, told_ending) in rows {
        let (report, proved) = repo.prove(level, None, false, false);
        let text = report.text();
        let matches = if told_ending {
            proved.is_ok() && report.exit == 5
                && report.stop_kind == std::collections::BTreeSet::from([cjin_report::StopKind::Told])
                && report.refusal.is_none()
                && text.matches("Jin was told to stop; it ended 0 runs and launched nothing more.").count() == 1
                && text.matches(REFUSED).count() == 1
                && !text.contains("tool fault:")
        } else {
            proved == Err(refused())
        };
        if !matches {
            wrong.push(format!("{site}: {proved:?}; exit {}; {text}", report.exit));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
