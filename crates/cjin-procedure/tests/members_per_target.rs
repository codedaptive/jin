// codechi:test zit
mod stand_ins;

use stand_ins::{ran, Repo};

#[test]
fn prove_selects_listing_members_per_cargo_target() {
    let mut repo = Repo::new();
    let bin = "rs:a/bin/a::b";
    let unit = "rs:a/unit/a::u";
    for (test, file) in [(bin, "a/bin_tests.rs"), (unit, "a/unit_tests.rs")] {
        repo.outcomes.insert(test.into(), "pass".into());
        repo.inline.insert(test.into(), file.into());
        repo.declared.push((file.into(), "zut".into()));
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        repo.reads.insert(test.into(), vec![]);
        repo.compiled.insert(test.into(), vec![]);
        repo.built_lists.insert(test.into(), vec!["a/src".into()]);
    }
    repo.states.insert("a/src".into(), "1".into());
    repo.base.insert("a/src".into(), "1".into());
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(ran(&first).iter().any(|test| test == bin), "{}", first.text());
    assert!(ran(&first).iter().any(|test| test == unit), "{}", first.text());

    repo.compiled.get_mut(unit).unwrap().push("a/src/lib_only.rs".into());
    repo.edit("a/src", "2");
    repo.edit("a/src/lib_only.rs", "1");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    assert!(ran(&report).iter().any(|test| test == unit),
        "the unit target builds from the added member of its stale listing: {}", report.text());
    assert!(!ran(&report).iter().any(|test| test == bin),
        "the bin target does not build from the added file: {}", report.text());
}
