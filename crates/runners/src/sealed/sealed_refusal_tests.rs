use receipts::{CoverEntry, EntryContent};

use super::sealed_refusal::sealed_refusal;

fn file(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: b"x".to_vec() } }
}

fn link(path: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::Link { target: "a.txt".into() } }
}

fn submodule(path: &str, uncommitted: &[u8]) -> CoverEntry {
    CoverEntry {
        path: path.into(),
        content: EntryContent::Submodule { commit: "0123abcd".into(), uncommitted: uncommitted.to_vec() },
    }
}

#[test]
fn no_entries_give_no_refusal() {
    assert_eq!(sealed_refusal(&[]), None);
}

#[test]
fn files_and_links_without_a_submodule_give_no_refusal() {
    assert_eq!(sealed_refusal(&[file("a.txt"), link("b"), file("src/c.rs")]), None);
}

#[test]
fn a_dirty_submodule_is_told_to_save_first() {
    let entries = [file("a.txt"), submodule("vendor/lib", b"diff --git a/x b/x\n")];
    assert_eq!(
        sealed_refusal(&entries).as_deref(),
        Some("the submodule vendor/lib has changes not yet committed: save them first")
    );
}

#[test]
fn a_clean_submodule_cannot_be_copied_yet() {
    let entries = [submodule("vendor/lib", b""), file("z.txt")];
    assert_eq!(sealed_refusal(&entries).as_deref(), Some("a sealed run cannot copy the submodule vendor/lib yet"));
}

#[test]
fn two_dirty_submodules_name_the_first_by_path_whatever_the_list_order() {
    let entries = [submodule("zeta", b"z"), submodule("alpha", b"a")];
    assert_eq!(
        sealed_refusal(&entries).as_deref(),
        Some("the submodule alpha has changes not yet committed: save them first")
    );
}

#[test]
fn a_clean_first_submodule_decides_over_a_dirty_later_one() {
    let entries = [submodule("b/dirty", b"change"), submodule("a/clean", b"")];
    assert_eq!(sealed_refusal(&entries).as_deref(), Some("a sealed run cannot copy the submodule a/clean yet"));
}

#[test]
fn a_dirty_first_submodule_decides_over_a_clean_later_one() {
    let entries = [submodule("a/dirty", b"change"), submodule("b/clean", b"")];
    assert_eq!(
        sealed_refusal(&entries).as_deref(),
        Some("the submodule a/dirty has changes not yet committed: save them first")
    );
}
