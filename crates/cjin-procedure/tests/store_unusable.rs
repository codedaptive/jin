// codechi:test zit
mod stand_ins;
use cjin_repo::FileStates;
use cjin_store::{Receipts, Unusable};
use stand_ins::{id, ran, Repo};

fn slower_path_store_case(proven: bool) {
    let mut repo = Repo::new();
    repo.unusable = Some("store unavailable".into());
    let clock = std::sync::atomic::AtomicU64::new(17);
    let report = if proven {
        let (report, result) = repo.proven_on_clock("zut", Some("a"), &clock);
        result.unwrap();
        report
    } else {
        let (report, result) = repo.prove_on_clock(&clock);
        result.unwrap();
        report
    };
    assert!(report.faults.is_empty());
    assert_ne!(report.exit, 4);
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::StoreUnusable, met: std::time::Duration::from_secs(17),
    }], "store unusable proven={proven}");
}

macro_rules! slower_path_store_rows {
    ($($name:ident: $proven:literal),+ $(,)?) => {
        $(#[test] fn $name() { slower_path_store_case($proven); })+
    };
}

slower_path_store_rows! {
    slower_path_store_prove: false,
    slower_path_store_proven: true,
}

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

fn stored_non_pass_output_case(outcome: &str, error: Option<&str>) {
    let unreadable = error.is_some();
    let test = id("a/test_two.py");
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    repo.outcomes.insert(test.clone(), outcome.into());
    repo.outputs.insert(test.clone(), "assertion failed".into());
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "first proof: {proved:?}; {}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == outcome), "{}", first.text());

    repo.edit("a/other.py", "2");
    repo.unreadable_output = error.map(String::from);
    let (report, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "{error:?}: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{error:?}: {}", report.text());
    assert!(!report.text().contains("tool fault"), "{error:?}: {}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), !unreadable, "{}", report.text());
    assert_eq!(ran(&report).contains(&test), unreadable, "{}", report.text());
    let said = repo.said.lock().unwrap().clone();
    let could_not_read: Vec<&String> = said.iter().filter(|line| line.starts_with("The store could not read a record")).collect();
    match error {
        Some(error) => assert_eq!(could_not_read, [&format!(
            "The store could not read a record ({error}): the tests it would have answered ran fresh.")], "{said:?}"),
        None => {
            assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == outcome && answer.message == "assertion failed"), "{}", report.text());
            assert!(could_not_read.is_empty(), "{said:?}");
        }
    }
    assert!(!report.findings.iter().any(|finding| error.is_some_and(|e| finding.contains(e))), "{}", report.text());
}

macro_rules! stored_non_pass_output_rows {
    ($($name:ident: ($outcome:expr, $error:expr)),+ $(,)?) => {
        $(#[test] fn $name() { stored_non_pass_output_case($outcome, $error); })+
    };
}

stored_non_pass_output_rows! {
    unreadable_fail_message_runs_fresh: ("fail", Some("record 7 cannot be read")),
    unreadable_error_output_runs_fresh: ("error", Some("record 7 cannot be read")),
    damaged_row_without_output_runs_fresh: ("error", Some("output_for: the observation has no output row")),
    damaged_row_not_text_runs_fresh: ("fail", Some("output_for: the stored output is not text")),
    readable_fail_is_answered: ("fail", None),
    readable_error_is_answered: ("error", None),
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
    let lines: Vec<_> = said.iter().filter(|line| Unusable::of(line).is_some_and(|e| e.reason == reason)).collect();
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

fn newest_stored_result(unusable: bool) {
    let test = id("a/test_one.py");
    let mut repo = Repo::new();
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    let (first, result) = repo.prove("zit", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&test), "{}", first.text());
    repo.edit("a/src.py", "2");
    let (second, result) = repo.prove("zit", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&second).contains(&test), "{}", second.text());
    repo.edit("a/src.py", "1");
    repo.edit("a/other.py", "2");
    if unusable { repo.newest_unusable.push(test.clone()); }
    let (report, result) = repo.prove("zit", Some("a"), false, true);
    result.unwrap();
    assert_eq!(ran(&report).contains(&test), unusable, "{}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), !unusable, "{}", report.text());
}

fn newest_doubtful_result(unusable: bool) {
    let test = id("a/test_one.py");
    let mut repo = Repo::new();
    repo.listing_rows = true;
    repo.uncertain.push("a/test_one.py".into());
    repo.states.insert("a/data.txt".into(), "1".into());
    repo.base.insert("a/data.txt".into(), "1".into());
    repo.reads.insert(test.clone(), vec!["a/data.txt".into()]);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&test), "{}", first.text());
    repo.edit("a/data.txt", "2");
    let (second, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&second).contains(&test), "{}", second.text());
    repo.edit("a/src.py", "2");
    if unusable { repo.newest_unusable.push(test.clone()); }
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(ran(&report).contains(&test), unusable, "{}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), !unusable, "{}", report.text());
}

fn newest_ignored_result(unusable: bool) {
    let test = id("a/test_one.py");
    let mut repo = Repo::new();
    repo.ignored.push(test.clone());
    repo.include_ignored = true;
    repo.listing_rows = true;
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&test), "{}", first.text());
    repo.edit("a/src.py", "2");
    let (second, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&second).contains(&test), "{}", second.text());
    if unusable { repo.newest_unusable.push(test.clone()); }
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(ran(&report).contains(&test), unusable, "{}", report.text());
    assert_eq!(report.findings.iter().any(|line| line.contains("receipt ") && line.contains("does not answer for 1 ignored tests")), unusable, "{}", report.text());
    if !unusable { assert_eq!(report.receipts.len(), 1, "{}", report.text()); }
}

fn newest_built_from_result(unusable: bool) {
    let test = id("a/test_three.py");
    let mut repo = Repo::new();
    repo.states.insert("a/gen.py".into(), "1".into());
    repo.base.insert("a/gen.py".into(), "1".into());
    let (older, newer) = if unusable { ("a/src.py", "a/gen.py") } else { ("a/gen.py", "a/src.py") };
    repo.compiled.insert(test.clone(), vec![older.into()]);
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&first).contains(&test), "{}", first.text());
    repo.compiled.insert(test.clone(), vec![newer.into()]);
    repo.edit("a/src.py", "2");
    let (second, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(ran(&second).contains(&test), "{}", second.text());
    repo.edit("a/gen.py", "2");
    if unusable { repo.newest_unusable.push(test.clone()); }
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(ran(&report).contains(&test), unusable, "{}", report.text());
    assert_eq!(report.ran.iter().any(|run| run.case.id == test && run.why.iter().any(|why| why.contains("a/gen.py"))), unusable, "{}", report.text());
}

fn older_pass_behind_unusable(stored: bool, unusable: bool) {
    let test = id("a/test_one.py");
    let mut repo = Repo::new();
    repo.ignored.push(test.clone());
    repo.include_ignored = true;
    repo.listing_rows = true;
    repo.states.insert("a/other.py".into(), "1".into());
    repo.base.insert("a/other.py".into(), "1".into());
    let (first, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(first.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{}", first.text());
    repo.edit("a/src.py", "2");
    let (second, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert!(second.ran.iter().any(|run| run.case.id == test && run.outcome == "pass"), "{}", second.text());
    repo.edit("a/src.py", "1");
    if stored { repo.edit("a/other.py", "2"); }
    if unusable { repo.newest_unusable.push(test.clone()); }
    let holding = repo.with_world(|world| {
        let states = world.repo.file_states(world.top).unwrap();
        let registrations = world.store.registrations_of(std::slice::from_ref(&test)).unwrap();
        let groups = cjin_store::groups_for(world.store,
            registrations.by_test.values().flatten().flat_map(|(_, rows)| rows.iter())).unwrap();
        cjin_procedure::holding_keys(world.config, &states, world.rows, &test, &registrations, &groups)
    });
    assert_eq!(holding.is_empty(), unusable, "{holding:?}");
    let (report, result) = repo.prove("zut", Some("a"), false, true);
    result.unwrap();
    assert_eq!(ran(&report).contains(&test), unusable, "{}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), stored && !unusable, "{}", report.text());
    assert_eq!(report.findings.iter().any(|line| line.contains("does not answer for 1 ignored tests")), !stored && unusable, "{}", report.text());
}

macro_rules! older_pass_rows {
    ($($name:ident: ($stored:literal, $unusable:literal)),+ $(,)?) => {
        $(#[test] fn $name() { older_pass_behind_unusable($stored, $unusable); })+
    };
}

older_pass_rows! {
    older_pass_receipt_usable: (false, false),
    older_pass_receipt_unusable: (false, true),
    older_pass_stored_usable: (true, false),
    older_pass_stored_unusable: (true, true),
}

macro_rules! newest_rows {
    ($($name:ident: $function:ident($unusable:literal)),+ $(,)?) => {
        $(#[test] fn $name() { $function($unusable); })+
    };
}

newest_rows! {
    newest_stored_usable: newest_stored_result(false),
    newest_stored_unusable: newest_stored_result(true),
    newest_doubtful_usable: newest_doubtful_result(false),
    newest_doubtful_unusable: newest_doubtful_result(true),
    newest_ignored_usable: newest_ignored_result(false),
    newest_ignored_unusable: newest_ignored_result(true),
    newest_built_from_usable: newest_built_from_result(false),
    newest_built_from_unusable: newest_built_from_result(true),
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
            "save_receipt_with_config" => "save_receipt_with_config",
            "receipt" => "receipt",
            "kept_children" => "kept_children",
            _ => unreachable!(),
        }, reason.clone()));
    }
    let (report, proved) = repo.prove(level, zone, false, false);
    assert!(proved.is_ok(), "{method}: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 0, "{method}: {}", report.text());
    assert_eq!(repo.said.lock().unwrap().iter().filter(|line| Unusable::of(line).is_some_and(|e| e.reason.contains(&reason))).count(),
        1, "{method}: {}", report.text());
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
    save_receipt_becomes_unusable: "save_receipt_with_config",
    receipt_after_save_becomes_unusable: "receipt",
    save_receipt_plain_failure: "save_fails",
    kept_child_receipt_for_becomes_unusable: "kept_children",
}

fn remember_listing_result(fails: bool) {
    let reason = "feedback save failed";
    let mut repo = Repo::new();
    repo.save_fails = fails.then(|| reason.to_string());
    let refusing = stand_ins::refusing::Refusing(&repo.store, &repo.refuse, &repo.asked, &repo.unreadable, &repo.unusable, &repo.unusable_at, &repo.save_fails, Default::default(), Default::default(), &repo.newest_unusable, &repo.unreadable_output);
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
