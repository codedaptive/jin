// codechi:test rit
//! One test per fix of the k9 review that the procedure carries, against the stand-ins; each fails on the k9 code.
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn a_changed_file_the_runner_lists_tests_in_is_judged_whatever_ting_guessed() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/check_one.py".into(), "1".into());
    }
    repo.outcomes.insert(id("a/check_one.py"), "pass".into());
    repo.edit("a/check_one.py", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("a/check_one.py declares no level")), "{}", report.text());
    assert!(ran(&report).contains(&id("a/check_one.py")), "{}", report.text());
}

#[test]
fn a_placement_warning_keeps_to_the_levels_asked_for() {
    let mut repo = Repo::new();
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("lib/test_loose.py".into(), "1".into());
    }
    repo.declared = vec![("lib/test_loose.py".into(), "zit".into())];
    repo.outcomes.insert(id("lib/test_loose.py"), "pass".into());
    repo.edit("lib/test_loose.py", "2");
    repo.edit("a/src.py", "2");
    repo.roots.push("lib".into());
    for level in ["zut", "zit"] {
        let (report, proved) = repo.prove(level, None, false, false);
        proved.unwrap();
        assert!(report.refusal.is_none());
        assert!(!ran(&report).contains(&id("lib/test_loose.py")));
        assert!(!report.findings.iter().any(|f| f.contains("lib/test_loose.py")));
    }
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap();
    assert!(report.refusal.is_none(), "{}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.contains("lib/test_loose.py declares level zit, a zone level, but lies in no zone")), "{}", report.text());
    assert!(ran(&report).contains(&id("lib/test_loose.py")), "{}", report.text());
}

/// Item 2: the stored-failure query is limited by scope in the store's own query: proving zone a never asks the
/// store for a test of zone b, whose stored failure stays unread.
#[test]
fn the_stored_failure_query_asks_the_store_only_for_tests_the_scope_may_hold() {
    let mut repo = Repo::new();
    repo.outcomes.insert(id("b/test_b.py"), "fail".into());
    let (full, _) = repo.prove("zut", None, false, true);
    assert_eq!(full.exit, 1, "{}", full.text());
    repo.edit("a/src.py", "2");
    repo.asked.lock().unwrap().clear();
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let asked = repo.asked.lock().unwrap().clone();
    assert!(!asked.is_empty(), "{}", report.text());
    assert!(!asked.iter().any(|prefix| id("b/test_b.py").starts_with(prefix.as_str())), "zone b's tests were asked for: {asked:?}");
    assert!(asked.iter().any(|prefix| id("a/test_one.py").starts_with(prefix.as_str())), "{asked:?}");
}

/// Item 3: a count that is incomplete is "not yet known": a run whose listing of a root failed says so in its size.
#[test]
fn a_size_with_a_failed_listing_is_not_yet_known() {
    let mut repo = Repo::new();
    repo.failing = vec!["py:a".into()];
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    let size = report.size.clone().unwrap_or_default();
    assert!(size.starts_with("size: how many tests this proof runs is not yet known") && size.contains("py:a"), "{size}");
}

/// Item 7 (ruling 69): a test is picked by what an earlier run saw it read, never by what it is built from.
#[test]
fn r69_what_a_test_is_built_from_never_picks_it_as_a_read() {
    let mut repo = Repo::new();
    repo.compiled.insert(id("a/test_three.py"), vec!["a/gen.py".into()]);
    for map in [&mut repo.states, &mut repo.base] {
        map.insert("a/gen.py".into(), "1".into());
    }
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.edit("a/gen.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(!report.ran.iter().any(|r| r.why.iter().any(|w| w.starts_with("an earlier run read a/gen.py"))),
        "a build input was taken for a read: {}", report.text());
}

/// Item 7 (ruling 69): a test reached only through uncertain edges is never spared when it is built from a changed
/// file, though it was seen to read files and last passed.
#[test]
fn r69_a_doubtful_test_built_from_a_changed_file_is_not_spared() {
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.uncertain = vec!["a/test_three.py".into()];
    repo.reaches.get_mut("a/src.py").unwrap().push("a/test_three.py".into());
    repo.reads.insert(id("a/test_three.py"), vec!["a/data.txt".into()]);
    repo.compiled.insert(id("a/test_three.py"), vec!["a/src.py".into()]);
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.edit("a/src.py", "2");
    let (report, _) = repo.prove("zut", Some("a"), false, false);
    assert!(ran(&report).contains(&id("a/test_three.py")), "a test built from the changed file was spared: {}", report.text());
}
