// codechi:test rit
//! One test per fix of the k10 review that the procedure carries, against the stand-ins; each fails on the k10 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn r74_a_full_receipt_includes_undeclared_tests() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/test_loose.py".into(), "1".into());
    }
    repo.outcomes.insert(id("a/test_loose.py"), "pass".into());
    let (full, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap();
    assert!(full.refusal.is_none(), "{}", full.text());
    assert_eq!(full.exit, 0, "{}", full.text());
    assert!(ran(&full).contains(&id("a/test_loose.py")));
    assert!(full.findings.iter().any(|f| f.contains("a/test_loose.py declares no level")));
    let (again, _) = repo.proven("zut", Some("a"));
    assert!(again.receipts.iter().any(|r| r.starts_with("zone:a zut: receipt") && r.contains("(every test")), "{}", again.text());
}

/// Item 1 (ruling 74): with no undeclared test in the node, a full run's receipt stands for every test.
#[test]
fn r74_a_full_run_with_nothing_left_out_is_complete() {
    let repo = Repo::new();
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    let (again, _) = repo.proven("zut", Some("a"));
    assert!(again.receipts.iter().any(|r| r.starts_with("zone:a zut: receipt") && r.contains("(every test")), "{}", again.text());
}

/// Item 2: a changed declared outside file that a test is built from (never seen read) breaks the receipt and picks
/// that test, before a receipt is written again.
#[test]
fn a_changed_outside_build_input_picks_the_tests_built_from_it() {
    let mut repo = Repo::new();
    repo.outside.insert("/outside/lib.rs".into(), "1".into());
    repo.compiled.insert(id("a/test_one.py"), vec!["/outside/lib.rs".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.outside.insert("/outside/lib.rs".into(), "2".into());
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(ran(&report).contains(&id("a/test_one.py")), "a test built from a changed outside file did not run: {}", report.text());
}

/// Item 7: the stored-failure query reaches the tests of a Cargo package at the top of the repository, whose ids
/// start `<runner>:/<kind>/`, when a zone inside it is proved.
#[test]
fn the_stored_failure_query_covers_a_top_level_cargo_package() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let asked = repo.asked.lock().unwrap().clone();
    let top = "rs:/unit/top::t";
    assert!(asked.iter().any(|prefix| top.starts_with(prefix.as_str())), "a top-level package's tests were not asked for: {asked:?} {}", report.text());
}

/// Item 7: with the repository node in scope, the stored-failure query asks only for the tests the scope may hold:
/// those of the zones proved and those declared above the zones, never every test of a runner.
#[test]
fn the_stored_failure_query_keeps_to_the_scope_with_the_repository_node() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("rit", None, false, false);
    let asked = repo.asked.lock().unwrap().clone();
    assert!(!asked.is_empty(), "{}", report.text());
    assert!(!asked.iter().any(|prefix| id("b/test_b.py").starts_with(prefix.as_str())), "zone b's tests were asked for: {asked:?}");
    assert!(asked.iter().any(|prefix| id("top/test_all.py").starts_with(prefix.as_str())), "{asked:?}");
}

#[test]
fn a_total_that_is_not_known_is_not_printed() {
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let text = report.text();
    assert_eq!(report.exit, 1, "{text}");
    let stop = report.stop_line.as_deref().expect("missing listing stop");
    assert!(stop.contains("its tests cannot be known"), "{text}");
    assert_eq!(text.lines().next_back(), Some(stop), "{text}");
    let summary = text.lines().find(|line| line.starts_with("how many tests there are is not yet known:"))
        .expect("missing unknown-total summary");
    assert_eq!(text.lines().rev().nth(1), Some(summary), "{text}");
    assert!(!summary.starts_with(|c: char| c.is_ascii_digit()), "{text}");
    assert!(!text.lines().any(|line| {
        line.split_once(" tests:").is_some_and(|(count, _)| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
    }), "{text}");
}
