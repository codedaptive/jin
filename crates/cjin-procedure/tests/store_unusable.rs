// codechi:test zit
mod stand_ins;
use cjin_repo::FileStates;
use cjin_store::{Receipts, Unusable};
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
        assert_eq!(repo.said.lock().unwrap().iter().filter(|line| line.contains(error)).count(), usize::from(unreadable), "{}", report.text());
        assert!(!report.findings.iter().any(|finding| finding.contains(error)), "{}", report.text());
    }
}

fn stored_non_pass_output_case(unreadable: bool) {
    let test = id("a/test_two.py");
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    repo.outcomes.insert(test.clone(), "fail".into());
    repo.outputs.insert(test.clone(), "assertion failed".into());
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "first proof: {proved:?}; {}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "fail"), "{}", first.text());

    repo.edit("a/other.py", "2");
    repo.outcomes.insert(test.clone(), "pass".into());
    if unreadable {
        repo.unreadable_output = Some("record 7 cannot be read".into());
    }
    let (report, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "unreadable={unreadable}: {proved:?}; {}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), !unreadable, "{}", report.text());
    assert_eq!(ran(&report).contains(&test), unreadable, "{}", report.text());
    if unreadable {
        assert_eq!(report.exit, 0, "{}", report.text());
        assert_eq!(repo.said.lock().unwrap().iter().filter(|line| line.as_str() ==
            "The store could not read a record (record 7 cannot be read): the tests it would have answered ran fresh.").count(), 1);
    } else {
        assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == "fail" && answer.message == "assertion failed"), "{}", report.text());
        assert!(repo.said.lock().unwrap().is_empty());
    }
    assert!(!report.findings.iter().any(|finding| finding.contains("record 7 cannot be read")), "{}", report.text());
}

macro_rules! stored_non_pass_output_rows {
    ($($name:ident: $unreadable:literal),+ $(,)?) => {
        $(#[test] fn $name() { stored_non_pass_output_case($unreadable); })+
    };
}

stored_non_pass_output_rows! {
    unreadable_non_pass_output_runs_fresh: true,
    readable_non_pass_output_is_answered: false,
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
    let said = repo.said.lock().unwrap();
    let lines: Vec<_> = said.iter().filter(|line| line.contains(reason)).collect();
    assert_eq!(lines.len(), 1, "{}", report.text());
    assert_eq!(Unusable::of(lines[0]).unwrap().reason, reason);
    assert!(!report.findings.iter().any(|finding| finding.contains(reason)), "{}", report.text());
    drop(said);

    repo.unusable = None;
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id(), receipt);
    let (after, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "after: {proved:?}; {}", after.text());
    assert_eq!(after.exit, 0, "{}", after.text());
    for test in &tests {
        assert!(after.answered.iter().any(|(case, _)| &case.id == test), "after: {}", after.text());
    }
}

fn failure_during_proof(method: &str) {
    let reason = format!("store failed at {method}");
    let repository = method == "kept_children";
    let (level, zone, node) = if repository { ("rit", None, "repo") } else { ("zit", Some("a"), "zone:a") };
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    let (first, proved) = repo.prove(level, zone, false, true);
    assert!(proved.is_ok(), "first proof: {proved:?}; {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    let before = repo.store.latest_receipt(node, level).unwrap().unwrap().id();
    let before_zut = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id();

    repo.edit("a/other.py", "2");
    if method == "save_fails" {
        repo.save_fails = Some(reason.clone());
    } else {
        repo.unusable_at = Some((match method {
            "groups_of" => "groups_of",
            "save_receipt" => "save_receipt",
            "receipt" => "receipt",
            "kept_children" => "kept_children",
            _ => unreachable!(),
        }, reason.clone()));
    }
    let (report, proved) = repo.prove(level, zone, false, false);
    assert!(proved.is_ok(), "{method}: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 0, "{method}: {}", report.text());
    assert_eq!(repo.said.lock().unwrap().iter().filter(|line| line.contains(&reason)).count(), 1, "{method}: {}", report.text());
    if method == "receipt" {
        assert!(!report.findings.iter().any(|finding| finding.contains("receipt  written")), "{}", report.text());
    } else {
        assert_eq!(repo.store.latest_receipt(node, level).unwrap().unwrap().id(), before, "{method}: {}", report.text());
        if !repository {
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap().id(), before_zut, "{method}: {}", report.text());
        }
    }
}

macro_rules! failure_rows {
    ($($name:ident: $method:literal),+ $(,)?) => {
        $(#[test] fn $name() { failure_during_proof($method); })+
    };
}

failure_rows! {
    groups_of_becomes_unusable: "groups_of",
    save_receipt_becomes_unusable: "save_receipt",
    receipt_after_save_becomes_unusable: "receipt",
    save_receipt_plain_failure: "save_fails",
    kept_child_receipt_for_becomes_unusable: "kept_children",
}

fn remember_listing_result(fails: bool) {
    let reason = "feedback save failed";
    let mut repo = Repo::new();
    repo.save_fails = fails.then(|| reason.to_string());
    let refusing = stand_ins::refusing::Refusing(&repo.store, repo.refuse, &repo.asked, &repo.unreadable, &repo.unusable, &repo.unusable_at, &repo.save_fails, Default::default(), Default::default(), &repo.unreadable_output);
    let states = FileStates(repo.states.clone());
    let result = cjin_procedure::remember_listing(&refusing, &states, "py:a", Some("why"));
    if fails {
        let err = result.expect_err("save failure must be returned");
        let unusable = Unusable::of(&err);
        assert!(unusable.is_some(), "missing Unusable tag: {err}");
        assert!(unusable.unwrap().reason.contains(reason), "{err}");
        assert!(err.contains(reason), "{err}");
    } else {
        assert!(result.is_ok(), "{result:?}");
    }
}

macro_rules! listing_rows {
    ($($name:ident: $fails:literal),+ $(,)?) => {
        $(#[test] fn $name() { remember_listing_result($fails); })+
    };
}

listing_rows! {
    remember_listing_plain_failure: true,
    remember_listing_success: false,
}
