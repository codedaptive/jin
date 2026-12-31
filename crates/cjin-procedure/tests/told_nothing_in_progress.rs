// codechi:test zit
mod stand_ins;

use cjin_runner::{RunFault, StopKind};
use stand_ins::Repo;

#[test]
fn told_stop_with_nothing_in_progress_ends_no_runs() {
    let mut repo = Repo::new();
    repo.git_fails.insert("left_out_files", RunFault::Stopped(StopKind::Refused, "git read not started".into()));
    repo.stop_at_git = Some("left_out_files");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 5, "{text}");
    assert!(text.lines().any(|line| line == "Jin was told to stop; it ended 0 runs and launched nothing more."), "{text}");
}
