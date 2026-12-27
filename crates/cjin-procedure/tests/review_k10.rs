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

#[test]
fn an_undeclared_outside_build_input_does_not_pick_its_test() {
    let mut repo = Repo::new();
    repo.outside.insert("/outside/lib.rs".into(), "1".into());
    repo.undeclared_outside.insert("/outside/lib.rs".into());
    repo.compiled.insert(id("a/test_one.py"), vec!["/outside/lib.rs".into()]);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&id("a/test_one.py")), "{}", first.text());
    use cjin_store::Receipts;
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some());
    repo.outside.insert("/outside/lib.rs".into(), "2".into());
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert!(!ran(&report).contains(&id("a/test_one.py")), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
}

#[test]
fn a_receipt_compares_only_declared_outside_paths() {
    use cjin_store::Receipts;

    let path = "/outside/lib.rs";
    let mut failures = Vec::new();
    for (label, stored, current, holds) in [
        ("declaration removed", "1", None, true),
        ("declaration removed, unreadable hash", "unreadable:3:x", None, true),
        ("declared, changed", "1", Some("2"), false),
    ] {
        let mut repo = Repo::new();
        repo.outside.insert(path.into(), stored.into());
        repo.reads.insert(id("a/test_one.py"), vec![path.into()]);
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert_eq!(receipt.outside.get(path).map(String::as_str), Some(stored), "{label}: {}", first.text());
        match current {
            Some(hash) => { repo.outside.insert(path.into(), hash.into()); }
            None => { repo.outside.remove(path); }
        }
        let (report, result) = repo.proven("zut", Some("a"));
        result.unwrap();
        let held = report.receipts.iter().any(|line| line.starts_with("zone:a zut: receipt"));
        let changed = report.text().contains("its receipt no longer holds (/outside/lib.rs changed)");
        if held != holds || changed == holds {
            failures.push((label, held, changed, report.text()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn an_outside_input_picks_its_reader_only_when_declared_or_its_name_is_unreadable() {
    use cjin_store::Receipts;

    let mut failures = Vec::new();
    for (label, path, declared_on_second_run, picked) in [
        ("readable undeclared", "/outside/lib.rs", false, false),
        ("replacement character", "/outside/lib\u{FFFD}.rs", false, true),
        ("escaped ASCII", "/outside/\\x41.rs", false, true),
        ("escaped byte", "/outside/a\\xffb.rs", false, true),
        ("uppercase escape", "/outside/\\xFF.rs", false, true),
        ("lone backslash", "/outside/a\\b.rs", false, true),
        ("readable declared", "/outside/lib.rs", true, true),
    ] {
        let mut repo = Repo::new();
        repo.outside.insert(path.into(), format!("{}names:x", cjin_rows::UNREADABLE));
        repo.reads.insert(id("a/test_one.py"), vec![path.into()]);
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(ran(&first).contains(&id("a/test_one.py")), "{label}: {}", first.text());
        let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        assert_eq!(receipt.outside.get(path).map(String::as_str), Some("unreadable:names:x"), "{label}: {}", first.text());
        if !declared_on_second_run {
            repo.outside.remove(path);
        }
        let (report, result) = repo.prove("zut", Some("a"), false, false);
        result.unwrap();
        let actual = ran(&report).contains(&id("a/test_one.py"));
        if actual != picked {
            failures.push((label, actual, picked, report.text()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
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
