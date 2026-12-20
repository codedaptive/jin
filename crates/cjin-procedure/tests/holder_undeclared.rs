// codechi:test zit
mod stand_ins;
use cjin_nodes::ROOT;
use cjin_store::Receipts;
use stand_ins::{ran, Repo};

const LOST: &str = "py:a/sub/::lost";
const HOLDER: &str = "a/test_gone.py";
const NAMED: &str = "a/test_gone.py declares no level";

fn holder_repo(sibling: Option<&str>) -> Repo {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", HOLDER] {
        repo.states.insert(file.into(), "1".into());
    }
    if let Some(level) = sibling {
        repo.states.insert("a/sub/test_kept.py".into(), "1".into());
        repo.declared.push(("a/sub/test_kept.py".into(), level.into()));
        repo.outcomes.insert("py:a/sub/test_kept.py::test_kept".into(), "pass".into());
    }
    repo.base = repo.states.clone();
    repo.undeclared.push(HOLDER.into());
    repo.outcomes.insert(LOST.into(), "pass".into());
    repo.holders.insert(LOST.into(), HOLDER.into());
    repo
}

fn held_at(repo: &Repo, node: &str, level: &str) -> bool {
    let receipt = repo.store.latest_receipt(node, level).unwrap();
    receipt.is_some_and(|r| r.tests.iter().any(|t| t.test == LOST))
}

#[test]
fn a_test_whose_holder_declares_no_level_runs_at_the_undeclared_levels() {
    for (row, sibling) in [("beside a declared zit file", Some("zit")), ("alone in its target", None)] {
        let mut repo = holder_repo(sibling);
        repo.edit("a/sub/unit.py", "2");
        let (report, proved) = repo.prove("rit", None, false, false);
        let text = report.text();
        proved.unwrap_or_else(|e| panic!("{row}: {e} {text}"));
        assert_eq!(report.exit, 0, "{row}: {text}");
        assert!(ran(&report).contains(&LOST.to_string()), "{row}: {text}");
        for (node, level, held) in [("zone:a", "zut", true), ("zone:a", "zit", false), (ROOT, "rit", true)] {
            assert_eq!(held_at(&repo, node, level), held, "{row} {node} {level}: {text}");
        }
        assert_eq!(report.findings.iter().filter(|f| f.contains(NAMED)).count(), 1, "{row}: {text}");
    }
}

#[test]
fn removing_the_holders_declaration_line_runs_nothing() {
    let mut repo = holder_repo(None);
    repo.undeclared.clear();
    repo.declared.push((HOLDER.into(), "zut".into()));
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert!(ran(&first).contains(&LOST.to_string()), "{}", first.text());
    assert!(held_at(&repo, "zone:a", "zut"), "{}", first.text());
    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.edit(HOLDER, "2");
    let (report, proved) = repo.prove("rit", None, false, false);
    let text = report.text();
    proved.unwrap_or_else(|e| panic!("{e} {text}"));
    assert_eq!(report.exit, 0, "{text}");
    assert!(!ran(&report).contains(&LOST.to_string()), "{text}");
    assert!(!report.findings.iter().any(|f| f.starts_with(LOST) && f.contains("dropped")), "{text}");
    assert!(held_at(&repo, "zone:a", "zut"), "{text}");
}
