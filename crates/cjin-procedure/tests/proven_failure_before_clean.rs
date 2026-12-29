mod stand_ins;

use cjin_repo::FileStates;
use cjin_rows::{Row, WT};
use cjin_store::{History, Inventories};
use stand_ins::Repo;

#[test]
fn matching_failure_still_answers_after_newer_clean_listing() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into()];
    let code = FileStates(repo.states.clone()).code_hash(&["a".into()]);
    repo.store.save_failed_inventory("py:a", "failure", &[Row::new(WT, "a/src.py", "1")], "1:broken").unwrap();
    let failure = format!("py:a\t{code}\tbroken\t\t\tfailure");
    let clean = format!("py:a\t{code}\t");
    repo.store.save_feedback("listing", &["py:a".into(), "failure".into()], &failure).unwrap();
    repo.store.save_feedback("listing", &["py:a".into(), "clean".into()], &clean).unwrap();
    let notes: Vec<_> = repo.store.findings().unwrap().into_iter().filter(|(kind, _)| kind == "listing").collect();
    assert_eq!(notes, vec![("listing".into(), failure), ("listing".into(), clean)]);
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);

    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.text().matches("the last listing of py:a failed").count(), 1, "{}", report.text());
    assert!(report.text().contains("broken"), "{}", report.text());
    assert!(!report.text().contains("the tests of py:a are not known"), "{}", report.text());
    assert!(repo.listed.lock().unwrap().is_empty(), "{}", report.text());
}
