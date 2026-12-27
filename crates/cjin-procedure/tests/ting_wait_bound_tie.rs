// codechi:test zit
mod stand_ins;

use cjin_ting::{NotReady, TingError};
use stand_ins::{Question, Repo};

#[test]
fn bound_tied_with_ting_wait_end_reports_ting_not_ready() {
    let mut repo = Repo::new();
    repo.sparse = vec!["b/test_b.py".into()];
    repo.edit("a/src.py", "2");
    let end = cjin_runner::ting_wait_end(None);
    repo.bound_on_left_out = Some(end);
    repo.ting_fails = Some((Question::Fresh, TingError::NotReady(NotReady::Silent(1))));
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(*repo.awaited.lock().unwrap(), [end]);
    assert_eq!(cjin_runner::deadline(), Some(end));
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    let wait = format!("the --within bound passed while Jin waited for Ting to be ready for {}; the wait was stopped.", repo.top().display());
    assert!(!report.text().contains(&wait), "{}", report.text());
    assert!(report.faults.iter().any(|fault| fault.reason == "ting-not-ready"), "{}", report.text());
    assert_eq!(stand_ins::failed(result), "4:Ting not ready, nothing run: Ting did not answer within 1 s\ntool fault: ting-not-ready; slower path: The same command once Ting is ready");
}
