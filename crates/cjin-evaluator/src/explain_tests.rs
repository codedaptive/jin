// codechi:test zut
use super::explain;
use cjin_rows::RunEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn hash(names: &[&str]) -> String {
    cjin_tree::names_hash(names.iter().map(|name| (*name, None)))
}

fn paths(names: &[&str]) -> BTreeSet<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn explained(moved: &[&str], evidence: Option<&RunEvidence>, listed: &[&str], end: &[&str]) -> bool {
    let folders: Vec<_> = moved.iter().map(|name| vec![PathBuf::from(name)]).collect();
    explain(&folders, evidence, &hash(listed), &hash(end), |own| {
        let left: Vec<_> = end.iter().copied().filter(|name| !own.iter().any(|path| path.ends_with(name))).collect();
        hash(&left)
    })
}

fn created(names: &[&str]) -> RunEvidence {
    RunEvidence { created: paths(names), ..Default::default() }
}

#[test]
fn a_created_name_explains_the_move() {
    let evidence = created(&["/w/src/own"]);
    assert!(explained(&["/w/src"], Some(&evidence), &["keep"], &["keep", "own"]));
}

#[test]
fn a_removed_name_explains_the_move() {
    let evidence = RunEvidence { removed: paths(&["/w/src/gone"]), ..Default::default() };
    assert!(explained(&["/w/src"], Some(&evidence), &["keep"], &["keep", "gone"]));
}

#[test]
fn an_unresolved_removed_name_does_not_explain_the_move() {
    let evidence = RunEvidence { removed: paths(&["/w/src/gone"]), unresolved: paths(&["/w/src/gone"]), ..Default::default() };
    assert!(!explained(&["/w/src"], Some(&evidence), &["keep"], &["keep", "gone"]));
}

#[test]
fn a_rename_explains_the_move_of_both_folders() {
    let renamed = [(PathBuf::from("/w/b/new"), PathBuf::from("/w/a/old"))].into();
    let evidence = RunEvidence { renamed, ..Default::default() };
    assert!(explained(&["/w/a", "/w/b"], Some(&evidence), &["keep"], &["keep", "old", "new"]));
}

macro_rules! unresolved_rename_case {
    ($name:ident, $unresolved:expr, $unresolved_folder:expr, $unresolved_name:expr, $resolved_folder:expr, $resolved_name:expr) => {
        #[test]
        fn $name() {
            let renamed = [(PathBuf::from("/w/b/new"), PathBuf::from("/w/a/old"))].into();
            let evidence = RunEvidence { renamed, unresolved: paths(&[$unresolved]), ..Default::default() };
            assert!(!explained(&[$unresolved_folder], Some(&evidence), &["keep"], &["keep", $unresolved_name]));
            assert!(explained(&[$resolved_folder], Some(&evidence), &["keep"], &["keep", $resolved_name]));
            assert!(!explained(&["/w/a", "/w/b"], Some(&evidence), &["keep"], &["keep", "old", "new"]));
        }
    };
}

unresolved_rename_case!(unresolved_rename_source_is_not_own, "/w/a/old", "/w/a", "old", "/w/b", "new");
unresolved_rename_case!(unresolved_rename_destination_is_not_own, "/w/b/new", "/w/b", "new", "/w/a", "old");

#[test]
fn an_untraced_run_explains_no_move() {
    assert!(!explained(&["/w/src"], None, &["keep"], &["keep", "own"]));
}

#[test]
fn a_name_the_walk_passes_over_explains_the_move() {
    let evidence = created(&["/w/a/__pycache__", "/w/b/own"]);
    assert!(explained(&["/w/a", "/w/b"], Some(&evidence), &["keep"], &["keep", "own"]));
}

#[test]
fn an_extra_name_the_run_did_not_make_is_not_explained() {
    let evidence = created(&["/w/src/own"]);
    assert!(!explained(&["/w/src"], Some(&evidence), &["keep"], &["keep", "other", "own"]));
}

#[test]
fn a_new_name_is_not_explained_by_empty_evidence() {
    assert!(!explained(&["/w/src"], Some(&RunEvidence::default()), &["keep"], &["keep", "own"]));
}

#[test]
fn equal_names_hold_without_asking_for_the_runs_own_names() {
    let moved = [vec![PathBuf::from("/w/src")]];
    let listed = hash(&["keep"]);
    for evidence in [None, Some(RunEvidence::default()), Some(created(&["/w/src/own"]))] {
        assert!(explain(&moved, evidence.as_ref(), &listed, &listed, |_| unreachable!()), "{evidence:?}");
    }
}

#[test]
fn every_moved_folder_needs_a_name_of_the_run() {
    let evidence = created(&["/w/a/own"]);
    assert!(!explained(&["/w/a", "/w/b"], Some(&evidence), &["keep"], &["keep", "own"]));
}

#[test]
fn a_name_traced_under_another_spelling_is_the_folders_own() {
    let evidence = created(&["/real/src/own"]);
    let moved = [vec![PathBuf::from("/w/src"), PathBuf::from("/real/src")]];
    let listed = hash(&["keep"]);
    let end = hash(&["keep", "own"]);
    assert!(explain(&moved, Some(&evidence), &listed, &end, |own| {
        if *own == paths(&["/w/src/own"]) { listed.clone() } else { end.clone() }
    }));
}
