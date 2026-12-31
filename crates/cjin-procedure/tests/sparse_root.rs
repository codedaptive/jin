// codechi:test zit
mod stand_ins;
use cjin_runner::RunFault;
use cjin_store::{Inventories, Receipts};
use stand_ins::{id, ran, Repo};

const V: &str = "a/v2/test_v.py";
const W: &str = "a/v2/test_w.py";

fn repo(sparse: &[&str], failing: &[&str]) -> Repo {
    let mut repo = Repo::new();
    repo.roots.push("a/v2".into());
    for file in [V, W] {
        for map in [&mut repo.states, &mut repo.base] {
            map.insert(file.into(), "1".into());
        }
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id(file), "pass".into());
    }
    repo.sparse = sparse.iter().map(|s| s.to_string()).collect();
    repo.failing = failing.iter().map(|s| s.to_string()).collect();
    repo.edit("a/src.py", "2");
    repo
}

fn listed_v2(repo: &Repo) -> bool {
    repo.listed.lock().unwrap().iter().any(|source| source == "py:a/v2")
}

macro_rules! sparse_root_cases {
    ($($name:ident: ($sparse:expr, $failing:expr, $listed:expr, $exit:expr, $left_out:expr, $ran:expr, $says:expr, $receipt:expr, $no_fault:expr, $last:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let repo = repo(&$sparse, &$failing);
            let (report, proved) = repo.prove("zut", Some("a"), false, true);
            let text = report.text();
            assert_eq!(listed_v2(&repo), $listed, "{text}");
            if let Some(exit) = $exit {
                assert_eq!(report.exit, exit, "{proved:?} {text}");
            }
            let mut tail = text.lines().rev();
            if report.exit == 1 {
                let stop = tail.next().unwrap();
                assert!(stop.contains("its tests cannot be known: the last listing of"), "{text}");
                assert_eq!(report.stop_line.as_deref(), Some(stop), "{text}");
                assert!(tail.next().is_some_and(|summary| summary.ends_with("exit 1")), "{text}");
            }
            if let Some(name) = $last {
                let line = format!("tool fault: left-out; slower path: prove in a folder that holds it: {name}");
                assert_eq!(tail.next(), Some(line.as_str()), "{text}");
            }
            let left_out: Vec<String> = report.left_out.iter().map(|(test, _)| test.clone()).collect();
            assert_eq!(left_out, $left_out, "{text}");
            assert!(text.contains($says), "{text}");
            if $no_fault {
                assert!(!text.contains("cannot be listed"), "{text}");
                assert!(!text.contains("cannot be known"), "{text}");
            }
            let ran = ran(&report);
            for file in $ran {
                assert!(ran.contains(&id(file)), "{file} {text}");
            }
            if let Some(complete) = $receipt {
                let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap();
                match complete {
                    Some(complete) => assert_eq!(receipt.unwrap().complete, complete, "{text}"),
                    None => assert!(receipt.is_none(), "{text}"),
                }
            }
        })+
    };
}

sparse_root_cases! {
    left_out_root_is_not_listed: ([V, W], ["py:a/v2"], false, Some(4), [V, W], ["a/test_one.py"], "py:a/v2 was not listed", Some(None::<bool>), true, Some("a/v2/test_v.py, a/v2/test_w.py, py:a/v2")),
    partly_present_root_is_listed: ([V], [] as [&str; 0], true, Some(4), [V], ["a/test_one.py", W], "left out a/v2/test_v.py", Some(None::<bool>), false, Some("a/v2/test_v.py")),
    present_root_whose_listing_fails_still_fails: ([] as [&str; 0], ["py:a/v2"], true, Some(1), [] as [&str; 0], [] as [&str; 0], "a/v2 cannot be listed", None::<Option<bool>>, false, None::<&str>),
    left_out_root_beside_a_failed_listing_exits_1: ([V, W], ["py:a/v2", "py:a"], false, Some(1), [V, W], [] as [&str; 0], "py:a/v2 was not listed", Some(None::<bool>), false, Some("a/v2/test_v.py, a/v2/test_w.py, py:a/v2")),
}

#[test]
fn left_out_root_beside_a_listing_told_to_stop_exits_4() {
    let mut repo = repo(&[V, W], &[]);
    repo.stopping = vec!["py:a".into()];
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert_eq!(report.exit, 4, "{proved:?} {text}");
    assert_eq!(text.lines().last(), Some("tool fault: left-out; slower path: prove in a folder that holds it: a/v2/test_v.py, a/v2/test_w.py, py:a/v2"), "{text}");
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{text}");
}

#[test]
fn an_unnamed_listing_failure_then_a_stop_after_it_keeps_exit_1() {
    let mut repo = repo(&[], &["py:a/v2"]);
    repo.bounded = vec![id("a/test_one.py")];
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert!(text.contains("a/v2 cannot be listed"), "{text}");
    assert!(text.contains("the bound passed"), "{text}");
    assert_eq!(report.exit, 1, "{proved:?} {text}");
    assert!(report.stop_kind.contains(&cjin_report::StopKind::Bound), "{text}");
    assert!(report.bound_left.tests.contains(&id("a/test_one.py")), "{text}");
    assert!(report.bound_left.roots.is_empty(), "{text}");
}

#[test]
fn a_bound_that_keeps_a_run_from_starting_names_its_tests() {
    let mut repo = repo(&[], &[]);
    repo.bounded = vec![id(V)];
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert!(text.contains("the bound passed"), "{proved:?} {text}");
    assert!(report.stop_kind.contains(&cjin_report::StopKind::Bound), "{text}");
    assert!(report.bound_left.tests.contains(&id(V)), "{text}");
    assert!(!report.ran.iter().any(|run| run.case.id == id(V)), "{text}");
}

#[test]
fn a_bound_that_keeps_every_run_from_starting_ends_on_the_bound_line() {
    let mut repo = repo(&[], &[]);
    let left = [id("a/test_one.py"), id("a/test_three.py"), id(V), id(W)];
    repo.bounded = left.to_vec();
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert_eq!(report.exit, 5, "{proved:?} {text}");
    assert!(report.ran.is_empty(), "{text}");
    let mut named = report.bound_left.tests.clone();
    named.sort();
    let mut expected = left.to_vec();
    expected.sort();
    assert_eq!(named, expected, "{text}");
    assert!(report.bound_left.roots.is_empty(), "{text}");
    let last = text.lines().last().unwrap_or_default();
    assert!(last.contains("the bound passed") && last.contains("0 test runs started"), "{text}");
}

#[test]
fn a_listing_whose_test_file_cannot_be_given_beside_a_left_out_root_exits_4() {
    let mut repo = repo(&[V, W], &["py:a/v2"]);
    repo.file_of_error = Some(RunFault::Failed("4:file_of failed".into()));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, true);
    let text = report.text();
    assert!(result.is_ok(), "{result:?} {text}");
    assert_eq!(report.exit, 4, "{text}");
    let fault = |reason: &str| report.faults.iter().find(|fault| fault.reason == reason);
    assert!(fault("listing-incomplete").is_some(), "{text}");
    let lacked = fault("left-out").map(|fault| fault.paths.clone());
    assert_eq!(lacked, Some(vec![V.to_string(), W.to_string(), "py:a/v2".to_string()]), "{text}");
    let refusal = report.refusal.as_deref().unwrap_or_default();
    assert!(refusal.contains(&id("a/test_one.py")) && refusal.contains("file_of failed"), "{text}");
    let left_out: Vec<&str> = report.left_out.iter().map(|(test, _)| test.as_str()).collect();
    assert_eq!(left_out, [V, W], "{text}");
    assert!(report.findings.iter().any(|line| line.contains("py:a/v2 was not listed")), "{text}");
    assert!(repo.store.inventories_of("py:a").unwrap().is_empty(), "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert!(report.ran.is_empty(), "{text}");
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{text}");
}

#[test]
fn a_full_checkout_lists_and_runs_the_root_a_sparse_run_left_out() {
    let mut repo = repo(&[V, W], &["py:a/v2"]);
    let (first, _) = repo.prove("zut", Some("a"), false, true);
    assert!(!listed_v2(&repo), "{}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{}", first.text());
    repo.sparse.clear();
    repo.failing.clear();
    let (report, proved) = repo.prove("zut", Some("a"), false, true);
    let text = report.text();
    assert_eq!(report.exit, 0, "{proved:?} {text}");
    assert!(listed_v2(&repo), "{text}");
    let ran = ran(&report);
    assert!(ran.contains(&id(V)) && ran.contains(&id(W)), "{text}");
    assert!(report.left_out.is_empty(), "{text}");
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{text}");
}

#[test]
fn a_complete_receipt_from_a_full_checkout_holds_in_a_sparse_folder_with_the_same_code() {
    let mut repo = repo(&[], &[]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(first.exit, 0, "{proved:?} {}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete, "{}", first.text());
    repo.sparse = vec![V.into(), W.into()];
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert_eq!(report.exit, 0, "{proved:?} {text}");
    assert!(text.contains("zone:a zut: receipt") && text.contains("holds (every test, 4 tests)"), "{text}");
    assert!(!text.contains("was not listed"), "{text}");
    assert!(report.left_out.is_empty() && report.ran.is_empty(), "{text}");
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().complete, "{text}");
}

#[test]
fn a_failed_listing_of_a_left_out_root_does_not_make_the_present_root_holding_it_unlistable() {
    let mut repo = repo(&[], &["py:a/v2"]);
    let (first, _) = repo.prove("zut", Some("a"), false, true);
    assert!(first.text().contains("a/v2 cannot be listed"), "{}", first.text());
    repo.sparse = vec![V.into(), W.into()];
    let (checked, _) = repo.proven("zut", Some("a"));
    let text = checked.text();
    assert!(!text.contains("cannot be known"), "{text}");
}

#[test]
fn a_sparse_no_zone_undeclared_test_is_not_listed_or_named() {
    let mut repo = Repo::new();
    repo.levels = Some(vec!["zut".into(), "zit".into()]);
    repo.edit("a/src.py", "2");
    repo.texts.insert("top/check_new.py".into(), "import top\n".into());
    repo.states.insert("top/check_new.py".into(), "1".into());
    repo.outcomes.insert("py:top/check_new.py::check_new".into(), "pass".into());
    repo.sparse = vec!["top/check_new.py".into()];
    let (report, proved) = repo.prove("zit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(!repo.listed.lock().unwrap().iter().any(|source| source == "py:top/check_new.py"), "{}", report.text());
    assert!(!report.findings.iter().any(|line| line.contains("top/check_new.py")), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn plan_names_the_root_holding_a_failed_sub_target_listing() {
    let mut repo = repo(&[], &[]);
    repo.edit("a/v2/src.py", "1");
    repo.seen_failing = vec!["py:a/v2".into()];
    repo.roots.retain(|root| root != "a/v2");
    repo.zones.push(("v".into(), vec!["a/v2".into()]));
    let (first, result) = repo.prove("zut", Some("v"), false, true);
    assert!(stand_ins::failed(result).starts_with("1:a/v2 does not compile"), "{}", first.text());
    assert_eq!(first.exit, 1, "{}", first.text());
    let (plan, _) = repo.prove("zut", Some("v"), true, true);
    let text = plan.text();
    assert!(text.contains("its tests cannot be known: the last listing of py:a failed"), "{text}");
    assert!(!text.contains("the last listing of py:a/v2"), "{text}");
}

#[test]
fn plan_does_not_apply_a_failed_root_listing_to_its_sub_target() {
    let mut repo = repo(&[], &[]);
    repo.seen_failing = vec!["py:a".into()];
    repo.roots.retain(|root| root != "a/v2");
    repo.zones.push(("v".into(), vec!["a/v2".into()]));
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    assert!(stand_ins::failed(result).starts_with("1:a does not compile"), "{}", first.text());
    assert_eq!(first.exit, 1, "{}", first.text());
    let (plan, _) = repo.prove("zut", Some("v"), true, true);
    let text = plan.text();
    assert!(!text.contains("the last listing of py:a failed"), "{text}");
}

#[test]
fn a_failed_listing_of_a_present_sub_target_still_makes_the_root_holding_it_unlistable() {
    let mut repo = repo(&[], &[]);
    repo.edit("a/v2/src.py", "1");
    repo.seen_failing = vec!["py:a/v2".into()];
    repo.roots.retain(|root| root != "a/v2");
    repo.zones.push(("v".into(), vec!["a/v2".into()]));
    let (first, _) = repo.prove("zut", Some("v"), false, true);
    assert!(first.text().contains("a/v2 does not compile"), "{}", first.text());
    let (checked, _) = repo.proven("zut", Some("a"));
    let text = checked.text();
    assert!(text.contains("the last listing of py:a failed"), "{text}");
}
