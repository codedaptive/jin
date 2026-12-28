// codechi:test rit
//! The k14 review's procedure items (REVIEW-k14.md, list one), through the procedure against the stand-ins; each fails
//! on the k14 code.
mod stand_ins;
use stand_ins::Repo;

#[test]
fn item_2_every_root_a_failed_build_stops_is_recorded_and_none_unvisited_is_cleared() {
    let mut repo = Repo::new();
    repo.seen_failing = vec!["py:a".into(), "py:b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert!(proved.is_err(), "{}", report.text());
    let (plan, _) = repo.prove("zut", Some("b"), true, false);
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert_eq!(plan.findings.iter().filter(|f| {
        f.contains("zone:b zut: its tests cannot be known: the last listing of py:b failed") && f.contains("b does not compile")
    }).count(), 1, "{}", plan.text());
    assert_eq!(plan.exit, 0, "{}", plan.text());
}
