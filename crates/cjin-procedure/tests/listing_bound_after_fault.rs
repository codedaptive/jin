// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn listing_bound_keeps_an_earlier_fault_in_the_report() {
    let mut repo = Repo::new();
    repo.faulting = vec!["py:a".into()];
    repo.bound_at = Some("py:b".into());
    let (report, result) = repo.prove("zut", None, false, true);
    let error = result.err().expect("the bound must stop listing");
    assert!(error.contains("stopped at the bound"), "{error}");
    assert!(error.contains("rs:a"), "{error}");
    assert!(!error.contains("py:a"), "{error}");
    assert!(!error.contains("py:b"), "{error}");
    assert!(report.refusal.as_deref().is_some_and(|text| text.contains("listing-timeout")), "refusal: {:?}", report.refusal);
}
