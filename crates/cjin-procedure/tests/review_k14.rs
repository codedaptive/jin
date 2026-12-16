// codechi:test rit
//! The k14 review's procedure items (REVIEW-k14.md, list one), through the procedure against the stand-ins; each fails
//! on the k14 code.
mod stand_ins;
use stand_ins::Repo;

/// Item 2: a build that fails for good under two runner roots fails both, and both are recorded: the next plan of the
/// second refuses. On k14 listing stopped at the first root, and the second, never listed, had its earlier failure
/// cleared.
#[test]
fn item_2_every_root_a_failed_build_stops_is_recorded_and_none_unvisited_is_cleared() {
    let mut repo = Repo::new();
    repo.broken = vec!["py:a".into(), "py:b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert!(proved.is_err(), "{}", report.text());
    let (plan, _) = repo.prove("zut", Some("b"), true, false);
    let refusal = plan.refusal.clone().unwrap_or_default();
    assert!(refusal.contains("the last listing of py:b failed") && refusal.contains("b does not compile"), "{}", plan.text());
}
