// codechi:test zit
mod stand_ins;

use cjin_store::Receipts;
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
            repo.uncollected = vec![("py:a".into(), "a/test_bad.py".into())];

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
