// codechi:test zit
mod stand_ins;

use cjin_report::{BoundLeft, StopKind};
use stand_ins::Repo;
use std::time::Instant;

macro_rules! before_listing {
    ($($name:ident: $zone:expr, $full:expr, [$($root:expr),* $(,)?], $no_roots_line:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            if std::env::var_os("CJIN_BOUND_LEFT_FACT_CHILD").is_none() {
                let output = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", stringify!($name), "--nocapture"])
                    .env("CJIN_BOUND_LEFT_FACT_CHILD", "1").output().unwrap();
                assert!(output.status.success(), "{}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
                return;
            }
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.bound_on_left_out = Some(Instant::now());
            let (report, result) = repo.prove("zut", $zone, false, $full);
            assert!(result.is_ok(), "{result:?}: {}", report.text());
            assert!(repo.listed.lock().unwrap().is_empty(), "{}", report.text());
            assert_eq!(report.bound_left, BoundLeft { roots: vec![$($root.into()),*], tests: vec![] }, "{}", report.text());
            if $no_roots_line {
                assert!(!report.text().contains("roots not listed"), "{}", report.text());
            }
        })+
    };
}

before_listing! {
    zone_bound_during_wait: Some("a"), false, ["py:a", "rs:a"], false,
    full_bound_during_wait_before_git: None, true, [], true,
}

#[test]
fn bound_after_git_names_only_changed_zone_roots() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "a/other".into(), "b".into()];
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.bounded_listings.push("py:a".into());
    let (report, result) = repo.prove("zut", None, false, false);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
    assert_eq!(report.bound_left, BoundLeft {
        roots: vec!["py:a".into(), "py:a/other".into()], tests: vec![],
    }, "{}", report.text());
}

#[test]
fn failed_listing_without_bound_leaves_fact_empty() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.broken.push("py:a".into());
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(report.text().contains("a does not compile"), "{}", report.text());
    assert_eq!(report.bound_left, BoundLeft::default());
}

#[test]
fn unfit_batch_ends_as_bound_and_names_its_tests() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "b".into()];
    repo.outcomes.retain(|id, _| id == "py:a/test_one.py::test_one" || id == "py:b/test_b.py::test_b");
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.budget = Some(1);
    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    assert!(result.is_ok(), "{result:?}: {}", report.text());
    assert_eq!(proved.launched, 1, "{}", report.text());
    assert_eq!(report.bound_left, BoundLeft { roots: vec![], tests: vec!["py:b/test_b.py::test_b".into()] }, "{}", report.text());
    assert!(report.stop_kind.contains(&StopKind::Bound), "{}", report.text());
    let line = report.stop_line.as_deref().unwrap_or("");
    assert!(line.contains("tests left:") && line.contains("py:b/test_b.py::test_b"), "{}", report.text());
}
