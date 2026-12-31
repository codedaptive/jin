// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{ran, Repo};

const LOW: &str = "rs:a/test/suite::low";
const HIGH: &str = "rs:a/test/suite::slow";
const FOLDER: &str = "a/tests/";

fn repo(high_in_folder: bool) -> Repo {
    let mut repo = Repo::new();
    for (test, file, level) in [(LOW, "a/tests/low.rs", "zit"), (HIGH, "a/tests/high.rs", "rit")] {
        repo.declared.push((file.into(), level.into()));
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.inline.insert(test.into(), file.into());
        repo.outcomes.insert(test.into(), "pass".into());
        repo.reads.insert(test.into(), vec![]);
    }
    if high_in_folder {
        repo.reads.insert(HIGH.into(), vec!["a/src.py".into()]);
        repo.inline.insert(HIGH.into(), FOLDER.into());
    }
    repo
}

fn zit_receipt(repo: &Repo, text: &str) {
    let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap_or_else(|| panic!("no zit receipt: {text}"));
    let held: Vec<&str> = receipt.tests.iter().map(|t| t.test.as_str()).collect();
    assert!(!held.contains(&HIGH), "{held:?} {text}");
}

fn names_fail(text: &str, test: &str) -> bool {
    text.lines().any(|line| line.contains(test)
        && (line.starts_with("answered fail ") || line.starts_with("ran fail ") || line.contains("has a stored fail")))
}

#[test]
fn a_stored_fail_pick_the_listing_places_in_a_higher_level_file_does_not_run() {
    let mut repo = repo(true);
    repo.outcomes.insert(HIGH.into(), "fail".into());
    let (first, _) = repo.prove("zit", Some("a"), false, true);
    assert!(ran(&first).contains(&HIGH.to_string()) && first.exit == 1, "{}", first.text());
    repo.placed_on_listing.insert(HIGH.into(), "a/tests/high.rs".into());
    repo.edit("a/src.py", "2");
    let (zit, _) = repo.prove("zit", Some("a"), false, false);
    let text = zit.text();
    assert!(zit.exit == 0 && !ran(&zit).contains(&HIGH.to_string()) && !names_fail(&text, HIGH), "{text}");
    zit_receipt(&repo, &text);
}

#[test]
fn a_zit_test_stored_fail_still_answers_at_zit() {
    let mut repo = repo(false);
    repo.outcomes.insert(LOW.into(), "fail".into());
    let (first, _) = repo.prove("zit", Some("a"), false, true);
    assert!(ran(&first).contains(&LOW.to_string()) && first.exit == 1, "{}", first.text());
    repo.edit("a/src.py", "2");
    let (zit, _) = repo.prove("zit", Some("a"), false, false);
    assert!(zit.exit == 1 && names_fail(&zit.text(), LOW), "{}", zit.text());
}

const MOVED: &str = "rs:b/test/suite::moved";

fn stored_failure_placement(level: &str, zone: Option<&str>, placement: Option<&str>, should_run: bool) {
    let mut repo = Repo::new();
    repo.cargo_roots.push("b".into());
    repo.declared.push(("b/tests/old.rs".into(), level.into()));
    repo.states.insert("b/tests/old.rs".into(), "1".into());
    repo.base.insert("b/tests/old.rs".into(), "1".into());
    repo.inline.insert(MOVED.into(), "b/tests/old.rs".into());
    repo.reads.insert(MOVED.into(), vec!["b/src.py".into()]);
    repo.outcomes.insert(MOVED.into(), "pass".into());
    let (initial, _) = repo.prove(level, zone, false, true);
    assert!(ran(&initial).contains(&MOVED.to_string()) && initial.exit == 0, "{}", initial.text());
    let node = if zone.is_some() { "zone:b" } else { "repo" };
    let receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
    assert!(receipt.tests.iter().any(|held| held.test == MOVED), "{}", initial.text());

    repo.edit("b/src.py", "2");
    repo.outcomes.insert(MOVED.into(), "fail".into());
    let (failed, _) = repo.prove(level, zone, false, false);
    assert!(ran(&failed).contains(&MOVED.to_string()) && failed.exit == 1, "{}", failed.text());

    if let Some(file) = placement {
        repo.undeclared.push(file.into());
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.placed_on_listing.insert(MOVED.into(), file.into());
    } else {
        repo.omit_from_listing.push(MOVED.into());
    }
    repo.edit("b/src.py", "3");
    repo.outcomes.insert(MOVED.into(), "pass".into());
    let (report, _) = repo.prove(level, zone, false, false);
    assert_eq!(ran(&report).contains(&MOVED.to_string()), should_run, "{}", report.text());
    if !should_run {
        assert!(!report.answered.iter().any(|(case, _)| case.id == MOVED), "{}", report.text());
    }
    assert_eq!(report.exit, 0, "{}", report.text());
    let receipt = repo.store.latest_receipt(node, level).unwrap().unwrap();
    assert_eq!(receipt.tests.iter().any(|held| held.test == MOVED), should_run, "{}", report.text());
}

macro_rules! placement_rows {
    ($(($name:ident, $level:expr, $zone:expr, $placement:expr, $should_run:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            stored_failure_placement($level, $zone, $placement, $should_run);
        })+
    };
}

placement_rows!(
    (zone_b_drops_failure_listed_in_zone_a_undeclared_file, "zut", Some("b"), Some("a/tests/moved.rs"), false),
    (zone_b_runs_failure_listed_in_its_undeclared_file, "zut", Some("b"), Some("b/tests/moved.rs"), true),
    (root_runs_failure_listed_in_zone_a_undeclared_file, "rit", None, Some("a/tests/moved.rs"), true),
    (root_runs_failure_listed_in_zone_b_undeclared_file, "rit", None, Some("b/tests/moved.rs"), true),
    (zone_b_drops_failure_listed_in_unzoned_file, "zut", Some("b"), Some("top/moved.rs"), false),
    (root_runs_failure_listed_in_unzoned_file, "rit", None, Some("top/moved.rs"), true),
    (zone_b_runs_failure_absent_from_listing, "zut", Some("b"), None, true),
);
