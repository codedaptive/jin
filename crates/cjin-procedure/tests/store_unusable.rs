// codechi:test zit
mod stand_ins;
use cjin_repo::FileStates;
use cjin_store::{Observations, Receipts, SavedRun, Unusable};
use stand_ins::{id, ran, Repo};

macro_rules! store_not_ready_rows {
    ($($name:ident: ($plan:expr, $at_read:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            let reason = "the database was written by a newer Jin";
            if $at_read {
                repo.unusable_at = Some(("receipt_for", reason.into()));
            } else {
                repo.unusable = Some(reason.into());
            }
            let (report, result) = repo.prove("zut", Some("a"), $plan, false);
            assert_eq!(stand_ins::failed(result), concat!(
                "4:store not ready, nothing run: the database was written by a newer Jin\n",
                "tool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"
            ), "{}", report.text());
            assert!(report.ran.is_empty(), "{}", report.text());
            assert_eq!(report.exit, 4, "{}", report.text());
            assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none());
        })+
    };
}

store_not_ready_rows! {
    store_not_ready_before_launch: (false, false),
    store_not_ready_plan: (true, false),
    store_not_ready_on_read: (false, true),
}

fn slower_path_store_case(proven: bool) {
    let mut repo = Repo::new();
    repo.unusable = Some("store unavailable".into());
    let clock = std::sync::atomic::AtomicU64::new(17);
    let (report, result) = if proven {
        repo.proven_on_clock("zut", Some("a"), &clock)
    } else {
        let (report, result) = repo.prove_picked_on_clock(&clock);
        (report, result.map(drop))
    };
    assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: store unavailable\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "proven={proven}");
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::StoreUnusable, met: std::time::Duration::from_secs(17),
    }], "store unusable proven={proven}");
    if proven {
        assert!(report.stop_line.is_none() && report.findings.is_empty(), "{}", report.text());
    }
    assert!(!repo.said.lock().unwrap().iter().any(|line| line.contains(Unusable::TAG)), "proven={proven}");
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
fn proven_ends_store_not_ready_when_the_store_fails_mid_read() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let clock = std::sync::atomic::AtomicU64::new(9);
    let (report, result) = repo.proven_on_clock("zut", Some("a"), &clock);
    assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: disk I/O error\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "receipt_for was not read: {}", report.text());
    assert_eq!(report.slower_paths, [cjin_report::SlowerPath {
        reason: cjin_report::SlowerReason::StoreUnusable, met: std::time::Duration::from_secs(9),
    }]);
    assert!(report.stop_line.is_none(), "{}", report.text());
    assert_eq!(report.findings, [
        "the tests of py:a are not known because no listing is kept for this code.",
        "the tests of rs:a are not known because no listing is kept for this code.",
    ], "{}", report.text());
}

#[test]
fn proven_keeps_a_miss_met_before_the_store_fails() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.reads_window.calls_before_failure.store(1, std::sync::atomic::Ordering::SeqCst);
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let clock = std::sync::atomic::AtomicU64::new(9);
    let (report, result) = repo.proven_on_clock("zut", None, &clock);
    assert_eq!(result, Ok(()), "{}", report.text());
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "the second receipt_for was not read: {}", report.text());
    assert_eq!(report.exit, 1, "{}", report.text());
    assert_eq!(report.stop_line.as_deref(), Some("not proven: zone:a zut has no receipt for its code. prove --level zut proves it."), "{}", report.text());
    assert_eq!(report.findings, [
        "the tests of py:a are not known because no listing is kept for this code.",
        "the tests of rs:a are not known because no listing is kept for this code.",
        "the tests of py:b are not known because no listing is kept for this code.",
        "store not ready, nothing run: disk I/O error",
    ], "{}", report.text());
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
    let text = report.text();
    let named = text.find("finding: store not ready, nothing run: disk I/O error").unwrap_or_else(|| panic!("{text}"));
    let stop = text.find("not proven: zone:a zut").unwrap_or_else(|| panic!("{text}"));
    assert!(named < stop, "{text}");
}

#[test]
fn proven_names_no_unreached_listing_after_a_store_cut() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = ["a", "b"].map(String::from).to_vec();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (initial, result) = repo.prove("zut", None, false, true);
    result.unwrap();
    assert_eq!(initial.exit, 0, "{}", initial.text());
    cjin_procedure::remember_listing(&repo.store, &FileStates(repo.states.clone()), "py:b", Some("b cannot be listed")).unwrap();
    repo.unusable_at = Some(("receipt_for", "disk I/O error".into()));
    let clock = std::sync::atomic::AtomicU64::new(9);
    let (report, result) = repo.proven_on_clock("zut", None, &clock);
    let text = report.text();
    assert!(!text.contains("the last listing of py:b failed"), "{text}");
    assert!(report.stop_line.is_none(), "{text}");
    assert_eq!(result, Err(cjin_runner::RunFault::Failed("4:store not ready, nothing run: disk I/O error\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), "{text}");
    assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "receipt_for was not read: {text}");
    assert_eq!(report.exit, 4, "{text}");
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{text}");
}

#[test]
fn a_bulk_read_error_is_store_not_ready_and_runs_nothing() {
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
        assert_eq!(proved.err(), unreadable.then(|| cjin_runner::RunFault::Failed("4:store not ready, nothing run: record 7 cannot be read\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first".into())), "{}", report.text());
        assert_eq!(report.exit, if unreadable { 4 } else { 0 }, "{}", report.text());
        assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), if unreadable { vec!["store-not-ready"] } else { vec![] }, "{}", report.text());
        assert!(report.ran.is_empty(), "unreadable={unreadable}: {}", report.text());
        for test in &tests {
            assert_eq!(report.answered.iter().any(|(case, _)| &case.id == test), !unreadable, "{test}: {}", report.text());
        }
        assert!(!repo.said.lock().unwrap().iter().any(|line| line.contains(error)), "{}", report.text());
        assert!(!report.findings.iter().any(|finding| finding.contains(error)), "{}", report.text());
    }
}

#[test]
fn proven_ends_store_not_ready_on_a_bulk_read_error() {
    let mut repo = Repo::new();
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?}; {}", first.text());
    assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_some(), "{}", first.text());
    repo.store.save_run(&SavedRun {
        test: &id("a/test_one.py"), key: "held", rows: &[], duration_ms: Some(1), platform: "test", outcome: "error",
        output: "newest error", caller: "prove", reason: None, group: None,
    }, &[]).unwrap();
    repo.unreadable = Some("record 7 cannot be read".into());
    let (report, result) = repo.proven("zut", Some("a"));
    assert_eq!(stand_ins::failed(result), "4:store not ready, nothing run: record 7 cannot be read\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first", "{}", report.text());
    assert_eq!(report.exit, 4, "{}", report.text());
    assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["store-not-ready"], "{}", report.text());
    assert!(report.stop_line.is_none() && report.findings.is_empty() && report.receipts.is_empty(), "{}", report.text());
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
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "{error:?}: {proved:?}; {}", report.text());
    assert_eq!(report.exit, 1, "{error:?}: {}", report.text());
    assert!(!report.text().contains("tool fault"), "{error:?}: {}", report.text());
    assert_eq!(report.answered.iter().any(|(case, _)| case.id == test), !unreadable, "{}", report.text());
    assert_eq!(ran(&report).contains(&test), unreadable, "{}", report.text());
    let said = repo.said.lock().unwrap().clone();
    assert!(!said.iter().any(|line| line.contains("could not read a record")), "{said:?}");
    let named: Vec<&String> = report.findings.iter().filter(|line| line.contains("result Jin cannot read (")).collect();
    match error {
        Some(error) => assert_eq!(named, [&format!("{test}: result Jin cannot read ({error})")], "{}", report.text()),
        None => {
            assert!(report.answered.iter().any(|(case, answer)| case.id == test && answer.outcome == outcome && answer.message == "assertion failed"), "{}", report.text());
            assert!(named.is_empty(), "{}", report.text());
        }
    }
}

macro_rules! stored_non_pass_output_rows {
    ($($name:ident: ($outcome:expr, $error:expr)),+ $(,)?) => {
        $(#[test] fn $name() { stored_non_pass_output_case($outcome, $error); })+
    };
}

stored_non_pass_output_rows! {
    unreadable_fail_message_runs_fresh: ("fail", Some("record 7 cannot be read")),
    unreadable_error_output_runs_fresh: ("error", Some("record 7 cannot be read")),
    damaged_row_without_output_runs_fresh: ("error", Some("its output cannot be read")),
    damaged_row_not_text_runs_fresh: ("fail", Some("its output cannot be decoded")),
    readable_fail_is_answered: ("fail", None),
    readable_error_is_answered: ("error", None),
}

#[test]
fn unusable_store_stops_without_overwriting_receipt() {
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
    let (control, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "control: {proved:?}; {}", control.text());
    assert_eq!(control.exit, 0, "{}", control.text());
    assert!(control.ran.is_empty(), "control: {}", control.text());
    let receipt = repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id();

    repo.edit("a/other.py", "3");
    repo.unusable = Some(reason.into());
    let (report, proved) = repo.prove("zit", Some("a"), false, false);
    assert_eq!(stand_ins::failed(proved), format!("4:store not ready, nothing run: {reason}\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"));
    assert!(report.ran.is_empty(), "{}", report.text());
    let said = repo.said.lock().unwrap();
    assert!(!said.iter().any(|line| line.contains(Unusable::TAG)), "{said:?}");
    assert!(!report.findings.iter().any(|finding| finding.contains(reason)), "{}", report.text());
    drop(said);

    repo.unusable = None;
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().unwrap().id(), receipt);
    let (after, proved) = repo.prove("zit", Some("a"), false, false);
    assert!(proved.is_ok(), "after: {proved:?}; {}", after.text());
    assert_eq!(after.exit, 0, "{}", after.text());
    assert!(after.ran.is_empty(), "after: {}", after.text());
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
        cjin_procedure::holding_keys(world.config, world.top, world.repo, &states, world.rows,
            world.runners, world.store, &test).unwrap()
    });
    assert_eq!(holding.is_empty(), unusable, "{holding:?}");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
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

fn failure_during_proof(method: &str, prefix: &str, receipt_written: Option<bool>) {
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
    let error = stand_ins::failed(proved);
    if repository {
        assert_eq!(report.ran.len(), 1, "{method}: {}", report.text());
        assert_eq!(report.ran[0].case.id, "py:top/test_all.py::test_all", "{method}: {}", report.text());
        assert_eq!(report.ran[0].outcome, "pass", "{method}: {}", report.text());
    } else {
        assert!(report.ran.is_empty(), "{method}: {}", report.text());
    }
    assert!(error.starts_with(&format!("4:{prefix}: {reason}")), "{method}: {error}");
    assert_eq!(report.receipt_written, receipt_written, "{method}: {}", report.text());
    if method != "save_fails" {
        assert!(repo.reads_window.failure_seen.load(std::sync::atomic::Ordering::SeqCst), "{method}: {}", report.text());
    }
    assert!(!repo.said.lock().unwrap().iter().any(|line| line.contains(Unusable::TAG)), "{method}: {}", report.text());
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
    ($($name:ident: ($method:literal, $prefix:literal, $written:expr)),+ $(,)?) => {
        $(#[test] fn $name() { failure_during_proof($method, $prefix, $written); })+
    };
}

failure_rows! {
    groups_of_becomes_unusable: ("groups_of", "store not ready, results not kept", Some(false)),
    save_receipt_becomes_unusable: ("save_receipt_with_config", "store not ready, results not kept", Some(false)),
    receipt_after_save_becomes_unusable: ("receipt", "store not ready, nothing run", None),
    save_receipt_plain_failure: ("save_fails", "store not ready, nothing run", None),
    kept_child_receipt_for_becomes_unusable: ("kept_children", "store not ready, results not kept", Some(false)),
}

fn remember_listing_result(fails: bool) {
    let reason = "feedback save failed";
    let mut repo = Repo::new();
    repo.save_fails = fails.then(|| reason.to_string());
    let refusing = stand_ins::refusing::Refusing(&repo.store, &repo.refuse, &repo.asked, &repo.unreadable, &repo.unusable, &repo.unusable_at, &repo.save_fails, Default::default(), Default::default(), &repo.newest_unusable, &repo.unreadable_output, &repo.reads_window, &repo.set_aside, &repo.newest_unusable_with_rows, &repo.damaged);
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
