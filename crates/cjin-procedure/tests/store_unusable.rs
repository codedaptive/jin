// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

#[test]
fn unreadable_stored_results_run_fresh() {
    let error = "record 7 cannot be read";
    let tests = [id("a/test_one.py"), id("a/test_two.py")];
    for unreadable in [false, true] {
        let mut repo = Repo::new();
        repo.states.insert("a/other.py".into(), "1".into());
        repo.base.insert("a/other.py".into(), "1".into());
        let (first, proved) = repo.prove("zit", Some("a"), false, true);
        assert!(proved.is_ok(), "first proof: {proved:?}");
        for test in &tests {
            assert!(ran(&first).contains(test), "first proof: {}", first.text());
        }
        assert_eq!(first.exit, 0, "{}", first.text());

        repo.edit("a/other.py", "2");
        if unreadable {
            repo.unreadable = Some(error.into());
        }
        let (report, proved) = repo.prove("zit", Some("a"), false, true);
        assert!(proved.is_ok(), "unreadable={unreadable}: {proved:?}; {}", report.text());
        assert_eq!(report.exit, 0, "unreadable={unreadable}: {}", report.text());
        for test in &tests {
            let answered = report.answered.iter().any(|(case, _)| &case.id == test);
            assert_eq!(answered, !unreadable, "{test}: {}", report.text());
            assert_eq!(ran(&report).contains(test), unreadable, "{test}: {}", report.text());
        }
        assert_eq!(report.findings.iter().filter(|finding| finding.contains(error)).count(), usize::from(unreadable), "{}", report.text());
    }
}

#[test]
fn unusable_store_runs_fresh_without_saving() {
    let reason = "the database was written by a newer Jin";
    let tests = [id("a/test_one.py"), id("a/test_two.py")];
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "first proof: {proved:?}; {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    for test in &tests {
        assert!(ran(&first).contains(test), "first proof: {}", first.text());
    }

    repo.edit("a/other.py", "2");
    let (control, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "control: {proved:?}; {}", control.text());
    assert_eq!(control.exit, 0, "{}", control.text());
    for test in &tests {
        assert!(control.answered.iter().any(|(case, _)| &case.id == test), "control: {}", control.text());
    }
    let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id();

    repo.edit("a/other.py", "3");
    repo.unusable = Some(reason.into());
    let (report, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "unusable store: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 0, "{}", report.text());
    for test in &tests {
        assert!(ran(&report).contains(test), "unusable store: {}", report.text());
    }
    assert_eq!(report.findings.iter().filter(|finding| finding.contains(reason)).count(), 1, "{}", report.text());

    repo.unusable = None;
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id(), receipt);
    let (after, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "after: {proved:?}; {}", after.text());
    assert_eq!(after.exit, 0, "{}", after.text());
    for test in &tests {
        assert!(after.answered.iter().any(|(case, _)| &case.id == test), "after: {}", after.text());
    }
}
