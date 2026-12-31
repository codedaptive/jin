// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn an_unnamed_listing_failure_stops_as_a_build_failure() {
    let mut repo = Repo::new();
    repo.broken = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert_eq!(stand_ins::failed(proved), "1:a does not compile");
    assert!(report.faults.is_empty());
    assert_eq!(report.refusal, None);
}
