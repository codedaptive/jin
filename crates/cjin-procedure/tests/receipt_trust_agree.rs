// codechi:test zit
mod stand_ins;
use stand_ins::{ran, Repo};

const IT: &str = "rs:a/unit/a::it::t";
const UNIT: &str = "rs:a/unit/a::lib::u";
const FOLDER: &str = "a/src/";

fn repo(placed_in_folder: &[&str]) -> Repo {
    let mut repo = Repo::new();
    for (test, file, level) in [(IT, "a/src/it_tests.rs", "zit"), (UNIT, "a/src/lib_tests.rs", "zut")] {
        repo.declared.push((file.into(), level.into()));
        repo.states.insert(file.into(), "1".into());
        repo.base.insert(file.into(), "1".into());
        let place = if placed_in_folder.contains(&test) { FOLDER } else { file };
        repo.inline.insert(test.into(), place.into());
        repo.outcomes.insert(test.into(), "pass".into());
        repo.reads.insert(test.into(), vec![]);
    }
    repo.edit("a/src.py", "2");
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert!(ran(&first).contains(&UNIT.to_string()) && !ran(&first).contains(&IT.to_string()), "{}", first.text());
    repo
}

fn verdict(repo: &Repo, level: &str) -> (bool, String) {
    let (report, proved) = repo.prove(level, Some("a"), false, false);
    let (check, checked) = repo.proven(level, Some("a"));
    let held = report.exit == 0 && !report.receipts.is_empty() && report.findings.iter().all(|f| !f.contains("not trusted"));
    let proven = check.exit == 0 && checked.is_ok();
    assert_eq!(held, proven, "prove and proven disagree: {proved:?} {}\n{checked:?} {}", report.text(), check.text());
    (held, report.text())
}

fn names_fail(text: &str, test: &str) -> bool {
    text.lines().any(|line| line.starts_with(&format!("answered fail {test} "))
        || line.contains(&format!("{test} has a stored fail for the code now")))
}

#[test]
fn a_stored_fail_the_zut_receipt_never_held_does_not_distrust_it_when_its_location_is_lost() {
    let mut repo = repo(&[]);
    repo.outcomes.insert(IT.into(), "fail".into());
    let (zit, _) = repo.prove("zit", Some("a"), false, true);
    assert!(ran(&zit).contains(&IT.to_string()) && zit.exit == 1, "{}", zit.text());
    let (held, text) = verdict(&repo, "zut");
    assert!(held, "location known: {text}");
    repo.inline.insert(IT.into(), FOLDER.into());
    let (held, text) = verdict(&repo, "zut");
    assert!(held && !names_fail(&text, IT), "location lost: {text}");
    let (held, text) = verdict(&repo, "zit");
    assert!(!held && names_fail(&text, IT), "location lost, at zit: {text}");
}

#[test]
fn a_stored_fail_of_a_zut_test_still_distrusts_the_zut_receipt() {
    for (case, from_start, lost_after) in [("known", false, false), ("lost after", false, true), ("lost from the start", true, false)] {
        let mut repo = repo(if from_start { &[UNIT] } else { &[] });
        repo.outcomes.insert(UNIT.into(), "fail".into());
        let (failed, _) = repo.prove("zut", Some("a"), false, true);
        assert!(ran(&failed).contains(&UNIT.to_string()) && failed.exit == 1, "{case}: {}", failed.text());
        if lost_after {
            repo.inline.insert(UNIT.into(), FOLDER.into());
        }
        let (held, text) = verdict(&repo, "zut");
        assert!(!held && names_fail(&text, UNIT), "{case}: {text}");
    }
}

#[test]
fn a_stored_fail_of_a_folder_placed_test_a_receipt_does_not_hold_still_distrusts_it() {
    const LATER: &str = "rs:a/unit/a::lib::later";
    let mut repo = repo(&[UNIT]);
    repo.inline.insert(LATER.into(), FOLDER.into());
    repo.outcomes.insert(LATER.into(), "fail".into());
    repo.reads.insert(LATER.into(), vec![]);
    let (failed, _) = repo.prove("zut", Some("a"), false, true);
    assert!(ran(&failed).contains(&LATER.to_string()) && failed.exit == 1, "{}", failed.text());
    let (held, text) = verdict(&repo, "zut");
    assert!(!held && names_fail(&text, LATER), "{text}");
}
