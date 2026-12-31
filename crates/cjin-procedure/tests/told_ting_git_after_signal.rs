// codechi:test zit
mod stand_ins;

use cjin_ting::{NotReady, StopKind, TingError};
use stand_ins::{Question, Repo};

#[test]
fn told_line_counts_ting_and_its_in_flight_sync() {
    let mut repo = Repo::new();
    repo.ting_fails = Some((Question::Fresh, TingError::NotReady(NotReady::Stopped(StopKind::Told, "Ting ended".into(), None))));
    repo.stop_at_await = true;
    repo.other_ends_at_await.push("Ting background sync");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert!(text.contains("Jin was told to stop; it ended 2 runs and launched nothing more."), "{result:?}: {text}");
}
