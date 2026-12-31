// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn listing_stops_are_named_in_met_order() {
    let mut repo = Repo::new();
    repo.failing.push("py:a".into());
    repo.stopping.push("py:b".into());
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");

    let picked = stand_ins::id("a/test_one.py");
    let unpicked = stand_ins::id("a/test_three.py");
    let picked_rows = [cjin_rows::Row::new(cjin_rows::WT, "a/gone_one.py", "1")];
    let unpicked_rows = [cjin_rows::Row::new(cjin_rows::WT, "a/gone_three.py", "1")];
    let rows = [picked_rows[0].clone(), unpicked_rows[0].clone()];
    cjin_store::Inventories::save_inventory_needing(&repo.store, "py:a", "old", &rows, &[picked.clone(), unpicked.clone()], &[], None,
        &[(picked.clone(), "a/test_one.py".into()), (unpicked.clone(), "a/test_three.py".into())]).unwrap();
    for (test, rows) in [(&picked, &picked_rows), (&unpicked, &unpicked_rows)] {
        cjin_store::Observations::save_run(&repo.store, &cjin_store::SavedRun {
            test, key: "old", rows, duration_ms: Some(1), platform: "test", outcome: "pass",
            output: "", caller: "prove", group: None, reason: None,
        }, &[]).unwrap();
    }

    let (report, proved) = repo.prove("zut", None, false, false);
    let error = stand_ins::failed(proved);
    assert!(error.starts_with("1:py:a/test_one.py::test_one tests a/gone_one.py, which no longer exists. Delete the test or point it at the new file."), "{error}");
    let gone = "py:a/test_three.py::test_three tests a/gone_three.py, which no longer exists. Delete the test or point it at the new file.\na cannot be listed";
    let told = "py:b: b listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
    let gone_indices: Vec<_> = report.findings.iter().enumerate().filter_map(|(index, line)| (line == gone).then_some(index)).collect();
    let told_indices: Vec<_> = report.findings.iter().enumerate().filter_map(|(index, line)| (line == told).then_some(index)).collect();
    assert_eq!(gone_indices.len(), 1, "{:?}", report.findings);
    assert_eq!(told_indices.len(), 1, "{:?}", report.findings);
    assert!(gone_indices[0] < told_indices[0], "{:?}", report.findings);
}
