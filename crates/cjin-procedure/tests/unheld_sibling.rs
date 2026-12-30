// codechi:test zit
mod stand_ins;

use cjin_store::{Inventories, Receipts};
use stand_ins::{id, Repo};

macro_rules! partial_receipt_file_pick {
    ($($name:ident: ($initial_b:expr, $runs_b:expr, $listing:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            repo.listing_rows = $listing;
            let file = "a/test_siblings.py";
            let a = id(file);
            let b = "py:a/test_siblings.py::test_b".to_string();
            repo.states.insert(file.into(), "1".into());
            repo.base.insert(file.into(), "1".into());
            repo.declared.push((file.into(), "zit".into()));
            repo.reaches.get_mut("a/src.py").unwrap().push(file.into());
            repo.outcomes.insert(a.clone(), "pass".into());
            repo.outcomes.insert(b.clone(), $initial_b.into());
            repo.edit("a/src.py", "2");

            let (first, result) = repo.prove("zit", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?} {}", first.text());
            assert_eq!(first.exit, 0, "{}", first.text());
            let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
            assert!(receipt.tests.iter().any(|held| held.test == a), "{}", first.text());
            assert_eq!(receipt.tests.iter().any(|held| held.test == b), !$runs_b, "{}", first.text());
            if $listing {
                let inventories = repo.store.inventories_of("py:a").unwrap();
                assert!(inventories.iter().any(|inventory| inventory.tests.contains(&a) && inventory.tests.contains(&b)), "{}", first.text());
            }

            repo.outcomes.insert(b.clone(), "pass".into());
            let (again, result) = repo.prove("zit", Some("a"), false, false);
            assert!(result.is_ok(), "{result:?} {}", again.text());
            assert_eq!(again.exit, 0, "{}", again.text());
            assert_eq!(again.ran.iter().any(|run| run.case.id == b), $runs_b, "{}", again.text());
            assert!(!again.ran.iter().any(|run| run.case.id == a), "{}", again.text());
            if $runs_b {
                assert!(again.answered.iter().any(|(case, answer)| case.id == a && answer.outcome == "pass"), "{}", again.text());
            } else {
                assert!(again.ran.is_empty(), "{}", again.text());
                assert!(again.receipts.iter().any(|line| line.starts_with("zone:a zit: receipt ")), "{}", again.text());
            }
            let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap();
            assert!(receipt.tests.iter().any(|held| held.test == a), "{}", again.text());
        })+
    };
}

partial_receipt_file_pick! {
    unheld_sibling_runs: ("skipped", true, true),
    no_listing_keeps_the_file_picked: ("skipped", true, false),
    fully_held_file_is_not_picked: ("pass", false, true),
}

fn keep_listings_current(repo: &Repo) {
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "Makefile", "1")];
    for source in ["py:a", "rs:a"] {
        let inventories = repo.store.inventories_of(source).unwrap();
        let inventory = inventories.first().unwrap();
        repo.store.save_inventory_needing(source, &cjin_rows::registration_key(&rows), &rows,
            &inventory.tests, &inventory.ignored, None, &inventory.test_files).unwrap();
    }
}

#[test]
fn matching_listing_keeps_product_file_with_inline_test_picked() {
    let mut repo = Repo::new();
    let inline = "rs:a/unit/lib::tests::inside".to_string();
    repo.inline.insert(inline.clone(), "a/src.py".into());
    repo.outcomes.insert(inline.clone(), "pass".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    keep_listings_current(&repo);
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(stand_ins::ran(&report).contains(&inline), "{}", report.text());
}

#[test]
fn matching_empty_listing_drops_product_file_pick() {
    let mut repo = Repo::new();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    keep_listings_current(&repo);
    repo.edit("a/src.py", "2");
    let (plan, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    assert!(!plan.planned.iter().any(|line| line.contains("the change reaches a/src.py")), "{:?}", plan.planned);
}

#[test]
fn no_stored_listing_keeps_product_file_pick() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (plan, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    assert!(plan.planned.iter().any(|line| line.contains("the change reaches a/src.py")), "{:?}", plan.planned);
}
