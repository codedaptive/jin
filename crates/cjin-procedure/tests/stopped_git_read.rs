// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

const TOLD: &str =
    "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn failing(read: &'static str, error: &str) -> Repo {
    let mut repo = Repo::new();
    repo.git_fails.insert(read, error.into());
    repo
}

#[test]
fn a_told_stop_during_a_listing_ends_prove_as_the_stop() {
    let told = "b listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (name, earlier, exit, finding, listed) in [
        ("stop alone", "", 5, None, vec!["py:b"]),
        ("fault before stop", "faulting", 4, Some("py:a: a listing was stopped at the 360 s deadline, with every process it started."), vec!["py:a", "py:b"]),
        ("fatal before stop", "broken", 4, Some("py:a: a does not compile"), vec!["py:a", "py:b"]),
        ("pending before stop", "failing", 5, None, vec!["py:a", "py:b"]),
    ] {
        let mut repo = Repo::new();
        repo.edit("b/src.py", "2");
        repo.stopping.push("py:b".into());
        if !earlier.is_empty() {
            repo.edit("a/src.py", "2");
        }
        match earlier {
            "faulting" => repo.faulting.push("py:a".into()),
            "broken" => repo.broken.push("py:a".into()),
            "failing" => repo.failing.push("py:a".into()),
            _ => {}
        }
        if earlier == "failing" {
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
            cjin_store::Inventories::save_inventory(&repo.store, "py:a", "old", &rows, &[stand_ins::id("a/test_old.py")], &[]).unwrap();
        }
        let (report, proved) = repo.prove("zut", None, false, false);
        assert_eq!(*repo.listed.lock().unwrap(), listed, "{name}");
        assert!(proved.is_ok(), "{name}: {proved:?}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.refusal, None, "{name}");
        if let Some(finding) = finding {
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == finding).count(), 1, "{name}: {:?}", report.findings);
        }
        assert_eq!(report.findings.iter().filter(|line| line.as_str() == told).count(), 1, "{name}: {:?}", report.findings);
        assert!(report.findings.iter().all(|line| !line.starts_with("py:b:")), "{name}: {:?}", report.findings);
        if earlier == "failing" {
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a cannot be listed").count(), 1, "{name}: {:?}", report.findings);
            assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["py:a/test_old.py::test_old"], "{name}");
        }
    }
    let test = stand_ins::id("a/test_old.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
    let mut repo = Repo::new();
    repo.broken.push("py:a".into());
    repo.stopping.push("py:b".into());
    cjin_store::Inventories::save_inventory(&repo.store, "py:a", "old", &rows, std::slice::from_ref(&test), &[]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert!(proved.is_ok(), "gone test before stop: {proved:?}");
    assert_eq!(report.exit, 1, "gone test before stop: {}", report.text());
    assert!(report.text().contains("tests a/test_old.py, which no longer exists"), "{}", report.text());
    assert!(report.text().contains("Jin was told to stop"), "{}", report.text());
    assert!(report.text().contains("1 run ended"), "{}", report.text());
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a does not compile").count(), 1, "gone test before stop: {:?}", report.findings);
}

#[test]
fn a_git_read_that_fails_after_a_stop_gives_the_stop_error() {
    let mut level_move = Repo::new();
    level_move.edit("a/src.py", "2");
    level_move.prove("zut", None, false, false).1.unwrap();
    level_move.edit("a/test_two.py", "2+x");
    level_move.git_fails.insert("blobs", cjin_runner::told_to_stop("declared_levels"));
    let mut edited = failing("blobs", &cjin_runner::told_to_stop("declaration_edits"));
    edited.edit("a/test_one.py", "2");
    let mut tracked = failing("files", &cjin_runner::told_to_stop("tracked_files"));
    tracked.sparse = vec!["b/src.py".into()];
    let mut placement = Repo::new();
    placement.edit("a/src.py", "2");
    placement.placement_error = Some(cjin_ting::TingError::Other(cjin_runner::told_to_stop("Ting placement")));
    let mut reach_note = Repo::new();
    reach_note.edit("a/src.py", "2");
    reach_note.notes.push(cjin_ting::Note { kind: "not-run".into(), detail: cjin_runner::told_to_stop("ccting reach") });
    let rows = [
        ("file_states", failing("file_states", &cjin_runner::told_to_stop("file_states")), "zut"),
        ("file_states_at", failing("file_states_at", &cjin_runner::told_to_stop("file_states_at")), "zut"),
        ("left_out_files", failing("left_out_files", &cjin_runner::told_to_stop("left_out_files")), "zut"),
        ("tracked_files", tracked, "zut"),
        ("declaration_edits", edited, "zut"),
        ("declared_levels", level_move, "zit"),
        ("Ting placement", placement, "zut"),
        ("ccting reach", reach_note, "zut"),
    ];
    let mut wrong = Vec::new();
    let bound = "a git read was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.";
    for (site, error, expected, fault, exit) in [
        ("walk stop", TOLD, TOLD, false, Some(5)),
        ("walk stop after listing fault", TOLD, TOLD, true, Some(4)),
        ("walk bound", bound, bound, false, None),
        ("walk other error", "cannot determine the test file", "4:cannot determine the test file\ntool fault: internal; slower path: the tests run by their own tool, without Jin", false, None),
    ] {
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        if fault {
            repo.edit("b/src.py", "2");
            repo.faulting.push("py:b".into());
        }
        if exit.is_none() {
            repo.edit("b/src.py", "2");
            repo.failing.push("py:b".into());
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "b/test_old.py", "1")];
            cjin_store::Inventories::save_inventory(&repo.store, "py:b", "old", &rows, &[stand_ins::id("b/test_old.py")], &[]).unwrap();
        }
        repo.file_of_error = Some(error.into());
        let (report, proved) = repo.prove("zut", None, false, false);
        let matches = match exit {
            Some(exit) => proved.is_ok() && report.exit == exit
                && report.findings.iter().any(|line| line == error)
                && report.refusal.is_none()
                && (!fault || report.findings.iter().any(|line| line == "py:b: b listing was stopped at the 360 s deadline, with every process it started."))
                && (!fault || report.faults.iter().filter(|item| item.reason == "listing-timeout").count() == 1),
            None => proved.as_ref().err().map(String::as_str) == Some(expected) && report.total_unknown && report.remaining == 1
                && report.pending.iter().map(|(case, _)| case.id.as_str()).eq([stand_ins::id("b/test_old.py").as_str()]),
        };
        if !matches {
            wrong.push(format!("{site}: {proved:?}; exit {}; total unknown {}; remaining {}; findings {:?}", report.exit, report.total_unknown, report.remaining, report.findings));
        }
    }
    for (site, mut repo, level) in rows {
        repo.finish_count.store(0, std::sync::atomic::Ordering::SeqCst);
        repo.runner_note = Some("runner note".into());
        let (report, proved) = repo.prove(level, None, false, false);
        let expected = cjin_runner::told_to_stop(site);
        let stopped = report.findings.iter().any(|line| line == &expected || site == "ccting reach" && line.contains(&expected));
        let ended = 1;
        if proved.as_ref().map_or(true, |proved| proved.stopped != ended) || report.exit != 5 || !report.total_unknown || report.refusal.is_some()
            || !stopped || report.findings.iter().any(|line| line.starts_with("ting:"))
            || site == "ccting reach" && report.wide.is_some()
            || !report.findings.iter().any(|line| line == "runner note")
            || repo.finish_count.load(std::sync::atomic::Ordering::SeqCst) != 1
        {
            wrong.push(format!("{site}: {proved:?}; exit {}; unknown {}; refusal {:?}; wide {:?}; findings {:?}; finishes {}", report.exit, report.total_unknown, report.refusal, report.wide, report.findings, repo.finish_count.load(std::sync::atomic::Ordering::SeqCst)));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_pre_walk_git_read_passes_the_bound_error_unchanged_to_the_cli() {
    for site in ["file_states_at", "left_out_files", "file_states"] {
        let bound = format!("{site} was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.");
        let (report, result) = failing(site, &bound).prove("zut", None, false, false);
        assert_eq!(result.unwrap_err(), bound, "{site}");
        assert!(report.total_unknown, "{site}");
        assert!(report.faults.is_empty(), "{site}: {:?}", report.faults);
    }
}

#[test]
fn proven_finishes_a_pre_walk_stop() {
    let stopped = cjin_runner::told_to_stop("proven file_states");
    let (report, result) = failing("file_states", &stopped).proven("zut", None);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(report.exit, 5);
    assert!(report.findings.contains(&stopped), "{:?}", report.findings);
    assert_eq!(report.stopped, 1);
}

#[test]
fn stop_keeps_only_finished_listings() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.stopping.push("py:b".into());
    repo.prove("zut", None, false, false).1.unwrap();
    let notes = cjin_store::History::findings(&repo.store).unwrap();
    let listings: Vec<_> = notes.iter().filter(|(kind, _)| kind == "listing")
        .map(|(_, line)| line.split('\t').next().unwrap()).collect();
    assert_eq!(listings, ["py:a"]);
}

#[test]
fn ting_bound_after_a_launch_counts_the_started_runs() {
    let mut repo = Repo::new();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.prepare_after_launch = Some("ting:Ting was stopped at the bound".into());
    let (report, result) = repo.prove("zut", None, false, true);
    assert_eq!(report.ran.len(), 2, "{}", report.text());
    let error = result.unwrap_err();
    assert!(error.contains("2 test runs started"), "{error}");
}

#[test]
fn proven_keeps_an_earlier_missing_receipt_when_a_read_stops() {
    let mut repo = Repo::new();
    repo.edit("b/src.py", "2");
    repo.prove("zut", Some("b"), false, false).1.unwrap();
    let test = stand_ins::id("b/test_unsettled.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "b/src.py", "2")];
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "failed", rows: &rows, duration_ms: 1, platform: "test", outcome: "fail",
        output: "", caller: "prove", group: None,
    }).unwrap();
    repo.file_of_error_for = Some((test, TOLD.into()));
    let (report, result) = repo.proven("zut", None);
    result.unwrap();
    assert_eq!(report.stopped, 1, "{}", report.text());
    assert!(report.findings.iter().any(|line| line.starts_with("not proven: zone:a")));
    assert_eq!(report.exit, 1);
}

#[test]
fn a_bounded_later_listing_with_a_gone_file_does_not_block_zut() {
    let mut repo = Repo::new();
    let file = "a/Tests/CartTests.swift";
    repo.swift_roots = vec!["a".into()];
    repo.declared.push((file.into(), "zit".into()));
    repo.edit(file, "2");
    repo.edit("a/test_one.py", "2");
    let root = format!("sw:{file}");
    repo.bound_listing.push(root.clone());
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/gone.swift", "1")];
    let test = format!("sw:{file}::CartTests/testCart");
    cjin_store::Inventories::save_inventory(&repo.store, &root, "old", &rows, std::slice::from_ref(&test), &[]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &stand_ins::id("b/test_other.py"), key: "old", rows: &rows, duration_ms: 1, platform: "test", outcome: "pass",
        output: "", caller: "prove", group: None,
    }).unwrap();
    let (report, result) = repo.prove("zit", Some("a"), false, false);
    result.unwrap();
    assert!(report.pending.iter().any(|(case, why)| case.id == test && why.iter().any(|line| line.contains("a/gone.swift"))), "{}", report.text());
    assert!(cjin_store::Receipts::latest_receipt(&repo.store, "zone:a", "zut").unwrap().is_some(), "{}", report.text());
}
