// codechi:test zit
mod stand_ins;
use cjin_nodes::ROOT;
use cjin_store::{CallerEnv, HeldTest, Receipts};
use stand_ins::{ran, Repo};

const LOST: &str = "py:a/sub/::lost";
const HOLDER: &str = "a/test_gone.py";

fn held_at(repo: &Repo, node: &str, level: &str) -> bool {
    repo.store.latest_receipt(node, level).unwrap().is_some_and(|r| r.tests.iter().any(|t| t.test == LOST))
}

fn holder_repo() -> Repo {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", HOLDER] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.declared.push((HOLDER.into(), "zut".into()));
    repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
    repo.states.insert(HOLDER.into(), "c0de01".into());
    repo.base = repo.states.clone();
    repo.holders.insert(LOST.into(), HOLDER.into());
    repo.outcomes.insert(LOST.into(), "pass".into());
    repo.reads.insert(LOST.into(), vec!["a/src.py".into()]);
    repo.reaches.get_mut("b/src.py").unwrap().push(HOLDER.into());
    repo
}

#[test]
fn a_holder_that_newly_belongs_at_rit_runs_when_a_zone_it_reaches_changed_since_its_result() {
    let mut repo = holder_repo();
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(held_at(&repo, "zone:a", "zut") && !held_at(&repo, ROOT, "rit"), "{}", first.text());

    repo.edit("b/src.py", "2");
    let (second, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", second.text()));
    assert_eq!(second.exit, 0, "{}", second.text());
    assert!(!ran(&second).contains(&LOST.to_string()), "{}", second.text());
    assert!(repo.store.latest_receipt(ROOT, "rit").unwrap().is_some(), "{}", second.text());

    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.texts.insert(HOLDER.into(), "pass\n".into());
    repo.edit(HOLDER, "c0de02");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report).iter().filter(|t| *t == LOST).count(), 1, "{}", report.text());
    assert!(held_at(&repo, ROOT, "rit"), "{}", report.text());
}

fn holder_after_b_edit(passage: Option<cjin_ting::Passage>, case: &str) -> Repo {
    let mut repo = holder_repo();
    if let Some(passage) = passage {
        repo.passages.insert((HOLDER.into(), vec!["b".into()]), passage);
    }
    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{case}: {e} {}", first.text()));
    assert_eq!(first.exit, 0, "{case}: {}", first.text());
    assert!(held_at(&repo, "zone:a", "zut") && !held_at(&repo, ROOT, "rit"), "{case}: {}", first.text());
    repo.edit("b/src.py", "2");
    let (second, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{case}: {e} {}", second.text()));
    assert_eq!(second.exit, 0, "{case}: {}", second.text());
    assert!(!ran(&second).contains(&LOST.to_string()), "{case}: {}", second.text());
    assert!(repo.store.latest_receipt(ROOT, "rit").unwrap_or_else(|e| panic!("{case}: {e}")).is_some(), "{case}: {}", second.text());
    repo
}

fn remove_holder_line(repo: &mut Repo) {
    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.texts.insert(HOLDER.into(), "pass\n".into());
    repo.edit(HOLDER, "c0de02");
}

#[test]
fn a_receipt_entry_without_a_held_result_does_not_stand_for_the_test() {
    let cases = [("skip", "r-skip", "skipped"), ("blank id", "", "pass")];
    let mut failed = Vec::new();
    for (case, result, outcome) in cases {
        let attempt = std::panic::catch_unwind(|| {
            let mut repo = holder_after_b_edit(None, case);
            let mut receipt = repo.store.latest_receipt(ROOT, "rit").unwrap_or_else(|e| panic!("{case}: {e}"))
                .unwrap_or_else(|| panic!("{case}: root receipt missing"));
            receipt.tests.push(HeldTest { test: LOST.into(), result: result.into(), outcome: outcome.into() });
            repo.store.save_receipt_with_commit(&receipt, &CallerEnv::new(), None, Some("c1")).unwrap_or_else(|e| panic!("{case}: {e}"));
            assert!(held_at(&repo, ROOT, "rit"), "{case}: latest receipt does not list {LOST}");
            remove_holder_line(&mut repo);
            let (report, proved) = repo.prove("rit", None, false, false);
            proved.unwrap_or_else(|e| panic!("{case}: {e} {}", report.text()));
            assert_eq!(report.exit, 0, "{case}: {}", report.text());
            assert_eq!(ran(&report).iter().filter(|t| *t == LOST).count(), 1, "{case}: {}", report.text());
        });
        if attempt.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn a_zone_covered_whole_because_ting_cannot_say_is_named() {
    let mut repo = holder_after_b_edit(Some(cjin_ting::Passage::CannotSay), "cannot say");
    remove_holder_line(&mut repo);
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    assert_eq!(report.exit, 0, "{}", report.text());
    assert_eq!(ran(&report).iter().filter(|t| *t == LOST).count(), 1, "{}", report.text());
    assert_eq!(report.findings.iter().filter(|finding| *finding ==
        "Ting cannot yet say whether a/test_gone.py reaches zone:b through its interface.").count(), 1, "{:?}", report.findings);
}

#[test]
fn a_zone_reached_through_its_interface_covers_only_the_files_that_reach_the_holder() {
    let mut repo = holder_repo();
    repo.states.insert("b/other.py".into(), "1".into());
    repo.base = repo.states.clone();
    repo.reads.insert(LOST.into(), vec!["a/src.py".into(), "b/src.py".into()]);
    repo.passages.insert((HOLDER.into(), vec!["b".into()]), cjin_ting::Passage::Through);

    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(held_at(&repo, "zone:a", "zut") && !held_at(&repo, ROOT, "rit"), "{}", first.text());

    repo.edit("b/other.py", "2");
    let (second, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", second.text()));
    assert_eq!(second.exit, 0, "{}", second.text());
    assert!(!ran(&second).contains(&LOST.to_string()), "{}", second.text());
    assert!(repo.store.latest_receipt(ROOT, "rit").unwrap().is_some(), "{}", second.text());

    repo.declared.retain(|(file, _)| file != HOLDER);
    repo.undeclared.push(HOLDER.into());
    repo.texts.insert(HOLDER.into(), "pass\n".into());
    repo.edit(HOLDER, "c0de02");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!ran(&report).contains(&LOST.to_string()), "{}", report.text());
    assert!(held_at(&repo, ROOT, "rit"), "{}", report.text());
}

#[test]
fn adding_only_the_holders_line_picks_nothing_on_the_receipt_path() {
    let mut repo = Repo::new();
    for file in ["a/sub/unit.py", HOLDER] {
        repo.states.insert(file.into(), "1".into());
    }
    repo.blobs.insert("c0de00".into(), "pass\n".into());
    repo.states.insert(HOLDER.into(), "c0de00".into());
    repo.base = repo.states.clone();
    repo.undeclared.push(HOLDER.into());
    repo.holders.insert(LOST.into(), HOLDER.into());
    repo.outcomes.insert(LOST.into(), "pass".into());
    repo.reads.insert(LOST.into(), vec![HOLDER.into(), "a/src.py".into()]);

    let (first, proved) = repo.prove("rit", None, false, true);
    proved.unwrap_or_else(|e| panic!("{e} {}", first.text()));
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(held_at(&repo, "zone:a", "zut") && held_at(&repo, ROOT, "rit"), "{}", first.text());

    repo.undeclared.clear();
    repo.declared.push((HOLDER.into(), "zut".into()));
    repo.blobs.insert("c0de01".into(), "# codechi:test zut\npass\n".into());
    repo.edit(HOLDER, "c0de01");
    let (report, proved) = repo.prove("rit", None, false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    assert_eq!(report.exit, 0, "{}", report.text());
    assert!(!ran(&report).contains(&LOST.to_string()), "{}", report.text());
    assert!(held_at(&repo, "zone:a", "zut") && !held_at(&repo, ROOT, "rit"), "{}", report.text());
}
