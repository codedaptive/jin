// codechi:test zit
mod stand_ins;

use cjin_rows::{Row, WT};
use cjin_store::{Observations, Receipts, SavedRun};
use stand_ins::Repo;

#[test]
fn unreadable_uncollected_file_is_named_once_and_its_node_does_not_hold() {
    let mut failed_rows = Vec::new();
    let no_readers = "a/test_bad.py is unreadable, so its tests are unknown and none of them run; no test Jin knows depends on it.";
    for (name, picked, read, expected) in [
        ("not picked", false, false, no_readers),
        ("picked", true, false, no_readers),
        ("met both ways", false, true,
            "a/test_bad.py is unreadable, so its tests are unknown and none of them run; the tests that depend on it: py:a/test_one.py::test_one."),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let mut twin = Repo::new();
            for candidate in [&mut repo, &mut twin] {
                candidate.cargo_roots.clear();
                candidate.edit("a/src.py", "2");
                if read {
                    candidate.edit("a/test_bad.py", cjin_rows::UNREADABLE);
                    candidate.reads.insert(stand_ins::id("a/test_one.py"), vec!["a/src.py".into(), "a/test_bad.py".into()]);
                }
                if picked {
                    candidate.declared.push(("a/test_bad.py".into(), "zut".into()));
                    candidate.base.insert("a/test_bad.py".into(), "1".into());
                    candidate.edit("a/test_bad.py", "2");
                }
            }
            repo.uncollected = vec![("py:a".into(), "a/test_bad.py".into(), true)];

            let (report, result) = repo.prove("zit", Some("a"), false, false);
            let (twin_report, twin_result) = twin.prove("zit", Some("a"), false, false);
            assert!(result.is_ok(), "{name}: {result:?}; {}", report.text());
            assert!(twin_result.is_ok(), "{name}: {twin_result:?}; {}", twin_report.text());
            assert_eq!(report.exit, twin_report.exit, "{name}: {}\ntwin: {}", report.text(), twin_report.text());
            let findings: Vec<_> = report.findings.iter()
                .filter(|line| line.contains("a/test_bad.py"))
                .collect();
            assert_eq!(findings.len(), 1, "{name}: {}", report.text());
            assert_eq!(findings[0], expected, "{name}: {}", report.text());
            assert!(!report.not_run.iter().any(|line| line.contains("a/test_bad.py")), "{name}: {}", report.text());
            assert!(report.not_run.iter().any(|line| line.contains("did not hold in zone:a")
                && line.contains("a file it holds is unreadable")), "{name}: {}", report.text());
            assert!(repo.store.latest_receipt("zone:a", "zut").unwrap().is_none(), "{name}: {}", report.text());
            let run = report.ran.iter().find(|run| run.case.id == stand_ins::id("a/test_one.py"))
                .unwrap_or_else(|| panic!("{name}: {}", report.text()));
            if read {
                assert!(run.rows.iter().any(|row| row.kind == cjin_rows::WT && row.name == "a/test_bad.py"
                    && row.hash.starts_with(cjin_rows::UNREADABLE)), "{name}: {}", report.text());
            }
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn readable_uncollected_file_is_named_and_its_receipt_is_partial() {
    let mut failed_rows = Vec::new();
    for (name, picked, full, recorded_read, should_stop, expected_count) in [
        ("not picked", false, false, None, false, 1),
        ("picked", true, false, None, true, 0),
        ("picked, stale stored pass", true, false, Some("a/src.py"), true, 0),
        ("full run, undeclared", false, true, None, true, 0),
        ("recorded read changed", false, false, Some("a/src.py"), true, 0),
        ("recorded read unchanged", false, false, Some("a/other.py"), false, 1),
        ("only its own file read", false, false, Some("a/test_broken.py"), false, 1),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            let mut twin = Repo::new();
            for candidate in [&mut repo, &mut twin] {
                candidate.cargo_roots.clear();
                candidate.edit("a/src.py", "2");
                candidate.base.insert("a/test_broken.py".into(), "1".into());
                candidate.edit("a/test_broken.py", if picked { "2" } else { "1" });
                if picked || recorded_read.is_some() {
                    candidate.declared.push(("a/test_broken.py".into(), "zut".into()));
                }
                if full {
                    candidate.undeclared.push("a/test_broken.py".into());
                }
                if let Some(path) = recorded_read {
                    candidate.base.insert("a/other.py".into(), "1".into());
                    candidate.edit("a/other.py", "1");
                    candidate.store.save_run(&SavedRun {
                        test: &stand_ins::id("a/test_broken.py"), key: "stored",
                        rows: &[Row::new(WT, path, "1")], duration_ms: Some(1),
                        platform: "test", outcome: "pass", output: "", caller: "prove", reason: None, group: None,
                    }, &[]).unwrap();
                }
            }
            repo.uncollected = vec![("py:a".into(), "a/test_broken.py".into(), false)];
            let (report, result) = repo.prove("zit", Some("a"), false, full);
            let (twin_report, twin_result) = twin.prove("zit", Some("a"), false, full);
            assert!(twin_result.is_ok(), "{name}: {twin_result:?}; {}", twin_report.text());
            if should_stop {
                assert!(matches!(result, Err(cjin_runner::RunFault::Failed(ref text))
                    if text == "1:Listing a: pytest could not collect a/test_broken.py:\nImportError"),
                    "{name}: {result:?}; {}", report.text());
            } else {
                assert!(result.is_ok(), "{name}: {result:?}; {}", report.text());
                assert_eq!(report.exit, twin_report.exit, "{name}: {}", report.text());
            }
            assert_eq!(report.findings.iter().filter(|line| line.as_str()
                == "Listing a: pytest could not collect a/test_broken.py:\nImportError").count(), expected_count,
                "{name}: {}", report.text());
            assert!(!report.findings.iter().any(|line| line.contains("a/test_broken.py") && line.contains("unreadable")),
                "{name}: {}", report.text());
            assert!(report.ran.iter().any(|run| run.case.id == "py:a/test_one.py::test_one"), "{name}: {}", report.text());
            let receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
            assert!(!receipt.complete, "{name}: {receipt:?}");
            assert!(!receipt.tests.iter().any(|test| test.test.starts_with("py:a/test_broken.py::")), "{name}: {receipt:?}");
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}

#[test]
fn picked_readable_uncollected_before_listing_bound_outranks_the_cut() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.roots = vec!["a".into(), "a/other".into()];
    repo.edit("a/src.py", "2");
    for file in ["a/test_broken.py", "a/other/test_later.py"] {
        repo.base.insert(file.into(), "1".into());
        repo.edit(file, "2");
        repo.declared.push((file.into(), "zut".into()));
    }
    repo.uncollected = vec![("py:a".into(), "a/test_broken.py".into(), false)];
    repo.bounded_listings.push("py:a/other".into());

    let (report, result) = repo.prove("zit", Some("a"), false, false);
    let text = report.text();
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:a/other"], "{text}");
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(report.exit, 1, "{text}");
    let cut = text.find("the bound passed").unwrap_or_else(|| panic!("{text}"));
    let fault = text.find("Listing a: pytest could not collect a/test_broken.py:")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(cut < fault, "{text}");
    assert_eq!(text.lines().last(), Some("ImportError"), "{text}");
}
