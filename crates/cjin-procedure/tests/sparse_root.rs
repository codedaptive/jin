// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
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
    ($($name:ident: ($sparse:expr, $failing:expr, $listed:expr, $exit:expr, $left_out:expr, $ran:expr, $says:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let repo = repo(&$sparse, &$failing);
            let (report, proved) = repo.prove("zut", Some("a"), false, true);
            let text = report.text();
            assert_eq!(report.exit, $exit, "{proved:?} {text}");
            assert_eq!(listed_v2(&repo), $listed, "{text}");
            let left_out: Vec<String> = report.left_out.iter().map(|(test, _)| test.clone()).collect();
            assert_eq!(left_out, $left_out, "{text}");
            assert!(text.contains($says), "{text}");
            let ran = ran(&report);
            for file in $ran {
                assert!(ran.contains(&id(file)), "{file} {text}");
            }
            if $exit == 4 {
                assert!(proved.is_ok(), "{proved:?} {text}");
                assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{text}");
            }
        })+
    };
}

sparse_root_cases! {
    left_out_root_is_not_listed: ([V, W], ["py:a/v2"], false, 4, [V, W], ["a/test_one.py"], "py:a/v2 was not listed"),
    partly_present_root_is_listed: ([V], [] as [&str; 0], true, 4, [V], ["a/test_one.py", W], "left-out"),
    present_root_whose_listing_fails_still_fails: ([] as [&str; 0], ["py:a/v2"], true, 1, [] as [&str; 0], [] as [&str; 0], "a/v2 cannot be listed"),
}

#[test]
fn a_full_checkout_lists_and_runs_the_root_a_sparse_run_left_out() {
    let mut repo = repo(&[V, W], &["py:a/v2"]);
    repo.reaches.get_mut("a/src.py").unwrap().extend([V.into(), W.into()]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(first.exit, 4, "{proved:?} {}", first.text());
    assert!(!listed_v2(&repo), "{}", first.text());
    repo.sparse.clear();
    repo.failing.clear();
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert_eq!(report.exit, 0, "{proved:?} {text}");
    assert!(listed_v2(&repo), "{text}");
    let ran = ran(&report);
    assert!(ran.contains(&id(V)) && ran.contains(&id(W)), "{text}");
    assert!(report.left_out.is_empty(), "{text}");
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
fn a_failed_listing_of_a_present_sub_target_still_makes_the_root_holding_it_unlistable() {
    let mut repo = repo(&[], &["py:a/v2"]);
    repo.roots.retain(|root| root != "a/v2");
    repo.zones.push(("v".into(), vec!["a/v2".into()]));
    let (first, _) = repo.prove("zut", Some("v"), false, true);
    assert!(first.text().contains("a/v2 cannot be listed"), "{}", first.text());
    let (checked, _) = repo.proven("zut", Some("a"));
    let text = checked.text();
    assert!(text.contains("the last listing of py:a failed"), "{text}");
}
