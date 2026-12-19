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
    let refusing = stand_ins::refusing::Refusing(&repo.store, repo.refuse, &repo.asked, &repo.unreadable, &repo.unusable, &repo.unusable_at, &repo.save_fails, Default::default(), Default::default(), &repo.newest_unusable, &repo.unreadable_output, &repo.closed, &repo.pruned);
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

fn prove_retention(case: &str) {
    use cjin_repo::LiveSet;
    use cjin_store::Live;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    let mut repo = Repo::new();
    repo.call = (case != "no_call").then_some(7);
    if matches!(case, "headed" | "head_error" | "stop_keeps_open_commit" | "head_moves_keeps_open_commit" | "within") {
        repo.head = Some("c0ffee1234567890".into());
    }
    if case == "head_error" {
        repo.git_fails.insert("head", cjin_runner::told_to_stop("git rev-parse"));
    }
    if case == "stop_keeps_open_commit" {
        repo.moved_head = Some(Err(cjin_runner::told_to_stop("git rev-parse")));
        repo.stopping.push("py:a".into());
    }
    if case == "head_moves_keeps_open_commit" {
        repo.moved_head = Some(Ok(Some("beef123456789012".into())));
    }
    if case == "within" {
        repo.moved_head = Some(Err(cjin_runner::told_to_stop("git rev-parse")));
        repo.budget = Some(1);
    }
    if case == "live" {
        repo.live = Ok(Some(LiveSet {
            folders: [PathBuf::from("x"), PathBuf::from("y")].into(),
            commits: ["c1".to_string()].into(),
        }));
    } else if case == "live_error" {
        repo.live = Err("git gone".into());
    }
    if case == "answered" {
        repo.states.insert("a/other.py".into(), "1".into());
        repo.base.insert("a/other.py".into(), "1".into());
    }
    if case == "held" || case == "proven" || case == "answered" {
        let (first, result) = repo.prove("zit", Some("a"), false, true);
        result.unwrap();
        assert_eq!(first.exit, 0);
        repo.closed.lock().unwrap().clear();
        repo.pruned.lock().unwrap().clear();
        if case == "answered" {
            repo.edit("a/other.py", "2");
        }
    }
    let report = if case == "proven" {
        let (report, result) = repo.proven("zit", Some("a"));
        result.unwrap();
        report
    } else {
        let (report, result) = repo.prove("zit", Some("a"), case == "plan", true);
        result.unwrap();
        report
    };
    assert_eq!(report.exit, if matches!(case, "stop_keeps_open_commit" | "within") { 5 } else { 0 }, "{}", report.text());
    if case == "within" {
        assert_eq!(report.ran.len(), 1, "{}", report.text());
        assert_eq!(report.remaining, 1, "{}", report.text());
        assert!(!repo.listed.lock().unwrap().is_empty());
    }
    assert!(!report.findings.iter().any(|finding| finding.contains("git gone")));
    let closed = repo.closed.lock().unwrap();
    let pruned = repo.pruned.lock().unwrap();
    if case == "plan" || case == "proven" {
        assert!(closed.is_empty());
        assert!(pruned.is_empty());
        return;
    }
    if case == "no_call" {
        assert!(closed.is_empty());
    } else {
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].0, 7);
        let holder = closed[0].1.as_ref().unwrap();
        assert_eq!(holder.folder, repo.top());
        assert_eq!(holder.commit.as_deref(), if matches!(case, "headed" | "stop_keeps_open_commit" | "head_moves_keeps_open_commit" | "within") { Some("c0ffee1234567890") } else { None }, "{case}");
        if case == "stop_keeps_open_commit" {
            assert!(!repo.listed.lock().unwrap().is_empty());
            return;
        }
        let results: BTreeSet<_> = report.ran.iter().map(|run| &run.result_id)
            .chain(report.answered.iter().map(|(_, answer)| &answer.result_id))
            .filter(|id| !id.is_empty()).cloned().collect();
        assert_eq!(holder.results.iter().cloned().collect::<BTreeSet<_>>(), results);
        assert_eq!(holder.results.len(), results.len());
        if case != "held" {
            assert!(!results.is_empty());
        }
        let receipts: BTreeSet<_> = ["zut", "zit"].into_iter().filter_map(|level| {
            let receipt = repo.store.latest_receipt("zone:a", level).unwrap()?.id();
            let prefix = &receipt[..12];
            let mentioned = report.receipts.iter().chain(&report.findings)
                .any(|line| line.contains(prefix) && (line.contains(" holds (") || line.contains(" written")));
            mentioned.then_some(receipt)
        }).collect();
        if case != "within" {
            assert!(!receipts.is_empty(), "{}", report.text());
        }
        assert_eq!(holder.receipts.iter().cloned().collect::<BTreeSet<_>>(), receipts);
        assert_eq!(holder.receipts.len(), receipts.len());
    }
    if case == "answered" {
        assert!(report.ran.is_empty(), "{}", report.text());
        assert!(!report.answered.is_empty(), "{}", report.text());
        let wrote_receipt = report.findings.iter().any(|line| line.contains("receipt ") && line.contains(" written"));
        assert_eq!(pruned.len(), usize::from(wrote_receipt), "{}", report.text());
    } else if case == "held" {
        assert!(report.ran.is_empty());
        assert!(pruned.is_empty());
    } else {
        assert!(!report.ran.is_empty());
        assert_eq!(pruned.len(), 1);
        assert!(pruned[0].versions.is_empty());
        let expected = if case == "live" {
            Some(Live { folders: vec!["x".into(), "y".into()], commits: vec!["c1".into()] })
        } else { None };
        assert_eq!(pruned[0].live, expected);
    }
}

macro_rules! retention_rows {
    ($($name:ident: $case:literal),+ $(,)?) => {
        $(#[test] fn $name() { prove_retention($case); })+
    };
}

retention_rows! {
    retention_saved: "saved",
    retention_headed: "headed",
    retention_head_error: "head_error",
    retention_stop_keeps_open_commit: "stop_keeps_open_commit",
    retention_within_keeps_open_commit: "within",
    retention_head_moves_keeps_open_commit: "head_moves_keeps_open_commit",
    retention_held: "held",
    retention_answered: "answered",
    retention_plan: "plan",
    retention_proven: "proven",
    retention_no_call: "no_call",
    retention_live: "live",
    retention_live_none: "live_none",
    retention_live_error: "live_error",
}
