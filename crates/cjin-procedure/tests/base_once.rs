// codechi:test zit
mod stand_ins;

use cjin_procedure::{Ask, DefaultBase};
use cjin_report::Report;
use stand_ins::{ran, Question, Repo};

#[test]
fn prove_diffs_against_the_resolved_commit() {
    let commit = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let mut repo = Repo::new();
    repo.revisions.insert(commit.into(), repo.base.clone());
    repo.edit("a/src.py", "2");
    repo.base = repo.states.clone();
    repo.ting_fails = Some((Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Missing)));
    let ask = Ask {
        level: "zut".into(), zone: None, base: "HEAD".into(), commit: commit.into(),
        include_ignored: false, plan: false, full: false, because: "asked".into(), jobs: 1,
        default_base: DefaultBase::None,
    };
    let mut report = Report::default();
    let (_, result) = repo.with_world(|world| cjin_procedure::prove(world, &repo.store, None, &ask, &mut report));
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(*repo.revisions_read.lock().unwrap(), [commit]);
    assert_eq!(ran(&report), ["py:a/test_one.py::test_one", "py:a/test_three.py::test_three"]);
}
