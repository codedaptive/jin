// codechi:test rit
//! The k14 review's procedure items (REVIEW-k14.md, list one), through the procedure against the stand-ins; each fails
//! on the k14 code.
mod stand_ins;
use stand_ins::Repo;

#[test]
fn item_2_every_root_is_visited_but_build_failures_do_not_answer_a_plan() {
    let mut repo = Repo::new();
    repo.broken = vec!["py:a".into(), "py:b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert!(proved.is_err(), "{}", report.text());
    for source in ["py:a", "py:b"] {
        assert!(repo.listed.lock().unwrap().iter().any(|root| root == source), "{source}");
    }
    let (plan, result) = repo.prove("zut", Some("b"), true, false);
    result.unwrap();
    assert!(plan.refusal.is_none(), "{}", plan.text());
    assert_eq!(plan.exit, 0, "{}", plan.text());
    assert!(!plan.text().contains("b does not compile"));
    assert_eq!(plan.findings.iter().filter(|line| line.contains("py:b") && line.contains("no listing is kept for this code")).count(), 1, "{}", plan.text());
}
