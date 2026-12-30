// codechi:test rit
//! The k13 review's procedure items (REVIEW-k13.md, list one), through the procedure against the stand-ins; each fails
//! on the k13 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

/// Adds `file` to the repository, committed at state 1.
fn add(repo: &mut Repo, file: &str) {
    for map in [&mut repo.states, &mut repo.base] {
        map.insert(file.into(), "1".into());
    }
}

/// Whether `text` says the tests of `file` would run.
fn would_run(text: &str, file: &str) -> bool {
    text.lines().any(|l| l.starts_with("would run") && l.contains(file))
}

#[test]
fn item_1_a_plan_names_an_undeclared_python_test_file() {
    let mut repo = Repo::new();
    add(&mut repo, "a/test_loose.py");
    repo.undeclared.push("a/test_loose.py".into());
    repo.outcomes.insert(id("a/test_loose.py"), "pass".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_loose.py".into());
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(plan.refusal.is_none(), "{text}");
    assert!(plan.findings.iter().any(|l| l.contains("a/test_loose.py declares no level. Add this line")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/test_loose.py, which declares no level")), "{text}");
    assert_eq!(plan.exit, 0, "{text}");
}

#[test]
fn item_1_a_plan_names_an_undeclared_integration_test_file() {
    let mut repo = Repo::new();
    let test = "rs:a/test/loose::works".to_string();
    add(&mut repo, "a/tests/loose.rs");
    repo.undeclared.push("a/tests/loose.rs".into());
    repo.inline.insert(test.clone(), "a/tests/loose.rs".into());
    repo.outcomes.insert(test, "pass".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    repo.reaches.get_mut("a/src.py").unwrap().push("a/tests/loose.rs".into());
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(plan.refusal.is_none(), "{text}");
    assert!(plan.findings.iter().any(|l| l.contains("a/tests/loose.rs declares no level. Add this line")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/tests/loose.rs, which declares no level")), "{text}");
    assert_eq!(plan.exit, 0, "{text}");
}

#[test]
fn item_1_a_file_without_listed_tests_is_not_planned_to_run() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(!would_run(&text, "a/src.py"), "{text}");
    assert!(text.lines().any(|l| l.starts_with("plan zone:a zut: not yet known") && l.contains("a/src.py")), "{text}");
    let (proof, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", proof.text()));
    repo.edit("a/src.py", "3");
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(!plan.planned.iter().any(|l| l.contains("not yet known") || l.contains("in a/src.py") || l.contains("reaches a/src.py")), "{text}");
    assert!(plan.planned.iter().any(|l| l.contains("the tests in a/test_one.py")), "{text}");
}

#[test]
fn a_plan_does_not_trust_an_unreadable_inventory_row() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.outside.insert("a".into(), "unreadable:3:1".into());
    let rows = [cjin_rows::Row::new(cjin_rows::LIST, "a", "unreadable:3:1")];
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "listed", &rows, &[], &[], None, &[]).unwrap();
    let (plan, proved) = repo.prove("zut", Some("a"), true, false);
    proved.unwrap();
    let text = plan.text();
    assert!(text.lines().any(|l| l.starts_with("plan zone:a zut: not yet known") && l.contains("a/src.py")), "{text}");
}

macro_rules! listing_retention {
    ($($name:ident: ($kind:literal, $kept:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            use cjin_store::History;
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.roots = vec!["a".into()];
            match $kind {
                "seen" => repo.seen_failing.push("py:a".into()),
                "fatal" => repo.broken.push("py:a".into()),
                _ => repo.failing.push("py:a".into()),
            }
            repo.edit("a/src.py", "2");
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            if $kind == "pending" {
                result.unwrap();
                assert_eq!(report.exit, 1, "{}", report.text());
            } else {
                assert!(stand_ins::failed(result).contains("a does not compile"), "{}", report.text());
            }
            let notes = repo.store.findings().unwrap();
            let failed_note = notes.iter().find_map(|(kind, note)| (kind == cjin_store::LISTING_NOTE_KIND)
                .then(|| note.strip_prefix("py:a\t").and_then(|s| s.split_once('\t'))).flatten()
                .filter(|(_, why)| !why.is_empty()));
            let (code, _) = failed_note.unwrap_or_else(|| panic!("{notes:?}"));
            assert_eq!(code == cjin_rows::NO_READS, !$kept, "{notes:?}");
            let (plan, _) = repo.prove("zut", Some("a"), true, false);
            assert!(plan.refusal.is_none(), "{}", plan.text());
            assert_eq!(plan.exit, 0, "{}", plan.text());
            let line = "the last listing of py:a failed";
            if $kept {
                assert_eq!(plan.findings.iter().filter(|f| f.contains("its tests cannot be known") && f.contains(line) && f.contains("a does not compile")).count(), 1, "{}", plan.text());
            } else {
                assert!(!plan.findings.iter().any(|f| f.contains(line)), "{}", plan.text());
            }
            let (proven, result) = repo.proven("zut", Some("a"));
            result.unwrap();
            assert!(proven.refusal.is_none(), "{}", proven.text());
            assert_eq!(proven.exit, 1, "{}", proven.text());
            assert_eq!(proven.stop_line.as_deref().is_some_and(|s| s.contains(line)), $kept, "{}", proven.text());
        }
    )+};
}

listing_retention! {
    listing_with_seen_reads_is_kept: ("seen", true),
    fatal_listing_without_reads_is_not_kept: ("fatal", false),
    pending_listing_without_reads_is_not_kept: ("pending", false),
}

fn package() -> (Repo, String) {
    let mut repo = Repo::new();
    repo.swift_roots = vec!["a".into()];
    for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
        add(&mut repo, file);
    }
    repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
    let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
    repo.outcomes.insert(test.clone(), "pass".into());
    repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
    repo.compiled.insert(test.clone(), vec!["a/Sources/Cart.swift".into()]);
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    assert!(ran(&first).contains(&test), "{}", first.text());
    (repo, test)
}

#[test]
fn item_5_a_target_test_picked_by_its_id_is_listed_and_runs() {
    let (mut repo, test) = package();
    repo.edit("a/Sources/Cart.swift", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", report.text()));
    assert!(ran(&report).contains(&test), "{}", report.text());
}

#[test]
fn item_5_a_new_test_file_of_a_target_with_unplaced_tests_is_not_empty() {
    let (mut repo, test) = package();
    repo.edit("a/Tests/ShopTests/NewTests.swift", "1");
    repo.declared.push(("a/Tests/ShopTests/NewTests.swift".into(), "zut".into()));
    repo.compiled.get_mut(&test).unwrap().push("a/Tests/ShopTests/NewTests.swift".into());
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", report.text()));
    let answered = report.answered.iter().any(|(case, _)| case.id == test);
    assert!(answered || ran(&report).contains(&test), "{}", report.text());
}

#[test]
fn proven_counts_the_tests_its_held_receipts_stand_for() {
    let repo = Repo::new();
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e:?} {}", first.text()));
    let (report, result) = repo.proven("zut", Some("a"));
    result.unwrap();
    let text = report.text();
    assert_eq!(report.exit, 0, "{text}");
    assert!(text.ends_with("2 tests: 2 answered (2 by receipt), 0 ran, 0 remaining. exit 0"), "{text}");
}
