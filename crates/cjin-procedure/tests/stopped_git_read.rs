// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn a_told_stop_during_a_listing_ends_prove_as_the_stop() {
    let told = "b listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    for (name, earlier, exit, refusal, listed) in [
        ("stop alone", "", 5, None, vec!["py:b"]),
        ("fault before stop", "faulting", 4, Some("py:a: a listing was stopped at the 360 s deadline, with every process it started.\n\
            tool fault: listing-timeout; slower path: a longer [limits] build"), vec!["py:a", "py:b"]),
        ("pending before stop", "failing", 1, None, vec!["py:a", "py:b"]),
    ] {
        let mut repo = Repo::new();
        repo.edit("b/src.py", "2");
        repo.stopping.push("py:b".into());
        if !earlier.is_empty() {
            repo.edit("a/src.py", "2");
        }
        match earlier {
            "faulting" => repo.faulting.push("py:a".into()),
            "failing" => repo.failing.push("py:a".into()),
            _ => {}
        }
        if earlier == "failing" {
            let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/src.py", "1"), cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "-")];
            let (tests, test_files) = stand_ins::py_listing(&["a/test_old.py"]);
            cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "old", &rows, &tests, &[], None, &test_files).unwrap();
        }
        let (report, proved) = repo.prove("zut", None, false, false);
        assert_eq!(*repo.listed.lock().unwrap(), listed, "{name}");
        assert!(proved.is_ok(), "{name}: {proved:?}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.refusal.as_deref(), refusal, "{name}");
        assert_eq!(report.findings.iter().filter(|line| line.as_str() == told).count(), 1, "{name}: {:?}", report.findings);
        assert!(report.findings.iter().all(|line| !line.starts_with("py:b:")), "{name}: {:?}", report.findings);
        if earlier == "failing" {
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a cannot be listed").count(), 1, "{name}: {:?}", report.findings);
            assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), ["py:a/test_old.py::test_old"], "{name}");
            let text = report.text();
            let lines: Vec<_> = text.lines().collect();
            assert_eq!(report.stop_kind, std::collections::BTreeSet::from([cjin_report::StopKind::Listing, cjin_report::StopKind::Told]), "{name}: {text}");
            assert_eq!(lines.last().copied(), Some("zone:a: its tests cannot be known: the last listing of py:a failed for the files it holds now (py:a: a cannot be listed). Fix what stopped it, then prove."), "{name}: {text}");
            assert!(lines.iter().position(|line| line.contains("Jin was told to stop; ")).is_some_and(|index| index < lines.len() - 1), "{name}: {text}");
        }
    }
    let mut repo = Repo::new();
    repo.broken.push("py:a".into());
    repo.stopping.push("py:b".into());
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert_eq!(stand_ins::failed(proved), "1:a does not compile");
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b"]);
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: a does not compile").count(), 0);

    let test = stand_ins::id("a/test_old.py");
    let rows = [cjin_rows::Row::new(cjin_rows::WT, "a/test_old.py", "1")];
    let mut repo = Repo::new();
    repo.broken.push("1:py:a".into());
    repo.stopping.push("py:b".into());
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "old", &rows,
        std::slice::from_ref(&test), &[], None, &[(test.clone(), "a/test_old.py".into())]).unwrap();
    cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
        test: &test, key: "old", rows: &rows, duration_ms: Some(1), platform: "test", outcome: "pass", reason: None,
        output: "", caller: "prove", group: None,
    }, &[]).unwrap();
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    let (report, proved) = repo.prove("zut", None, false, false);
    let error = stand_ins::failed(proved);
    assert!(error.starts_with("1:py:a/test_old.py::test_old tests a/test_old.py, which no longer exists."), "gone test before stop: {error}");
    assert!(error.contains("a does not compile"), "gone test before stop: {error}");
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:a: 1:a does not compile").count(), 0, "gone test before stop: {:?}", report.findings);
}
