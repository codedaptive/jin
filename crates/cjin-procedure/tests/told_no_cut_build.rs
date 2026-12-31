// codechi:test zit
mod stand_ins;

use cjin_runner::{RunFault, StopKind};
use stand_ins::Repo;

#[test]
fn told_line_excludes_runs_ended_before_the_call() {
    let mut repo = Repo::new();
    repo.git_fails.insert("left_out_files", RunFault::Stopped(StopKind::Ended, "git read ended".into()));
    repo.stop_at_git = Some("left_out_files");
    repo.other_ends_at_git.push("background git read");
    cjin_runner::request_stop();
    cjin_runner::note_run_end();
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    let text = report.text();
    assert_eq!(proved.stopped, 0, "{result:?}: {text}");
    assert!(text.contains("Jin was told to stop; it ended 2 runs and launched nothing more."), "{result:?}: {text}");
}
