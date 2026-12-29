use super::sweep_rows;
use crate::calls::unmet::unread_input;
use crate::pruning::live::tests::Inputs;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::TypedValue::{Blob, Int, Text};
use cjin_rows::program_hash;
use std::sync::Mutex;

#[test]
fn removes_only_the_unreadable_member_outside_readable_linked_sets() {
    let digest = program_hash(b"[4]");
    let mut kept = Inputs::damaged_member("build:cargo:b", 4).to_vec();
    kept.push(("input_sets", values(&[("digest", &digest), ("members", "[4]")], &[])));
    kept.push(("input_links", values(&[("scope", "test"), ("owner", "t"), ("key", "k"), ("digest", &digest)], &[])));
    let mut rows = Inputs::damaged_member("build:cargo:a", 3).to_vec();
    rows.extend(kept.clone());
    let store = Inputs(Mutex::new(rows));
    let mut unread = Vec::new();
    sweep_rows(&store, &[], &mut unread).unwrap();
    assert_eq!(store.0.into_inner().unwrap(), kept);
    assert_eq!(unread.len(), 2);
    for (position, owner) in [(3, "the cargo build inputs of a"), (4, "t")] {
        let key = vec![Some(Text("inputs".into())), Some(Text("input_members".into())), Some(Blob(vec![0xff])), Some(Int(position))];
        let finding = unread.iter().find(|item| item.key == key).unwrap();
        assert_eq!(finding.unread.name, owner);
        assert_eq!(finding.unread.reason, "its digest cannot be read");
    }
}

#[test]
fn readable_member_at_the_same_position_survives_and_damage_is_named_once() {
    let [row, member] = Inputs::damaged_member("build:cargo:a", 3);
    let kept = vec![row, ("input_members", values(&[("digest", "")], &[("position", 3)]))];
    let mut rows = kept.clone();
    rows.push(member);
    let store = Inputs(Mutex::new(rows));
    let mut unread = vec![unread_input("input_members", vec![Some(Blob(vec![0xff])), Some(Int(3))],
        "the cargo build inputs of a", "its digest cannot be read")];
    sweep_rows(&store, &[], &mut unread).unwrap();
    assert_eq!(store.0.into_inner().unwrap(), kept);
    assert_eq!(unread.len(), 1);
}

#[test]
fn only_a_readable_link_to_a_verified_set_holds_the_position() {
    let digest = program_hash(b"[3]");
    let link = |scope: &str, owner: &str, key: &str| {
        ("input_links", values(&[("scope", scope), ("owner", owner), ("key", key), ("digest", &digest)], &[]))
    };
    let listing = link("inventory", "cargo:pkg", "k");
    let group = "the cargo build inputs of a";
    for (case, members, links, held, owner) in [
        ("inventory", "[3]", vec![listing.clone()], true, "the cargo listing of pkg"),
        ("shared", "[3]", vec![listing.clone(), link("test", "z", "k")], true, "z"),
        ("unlinked", "[3]", vec![], false, group),
        ("wrong digest", "[3,4]", vec![listing], false, group),
        ("empty scope", "[3]", vec![link("", "t", "k")], false, group),
        ("empty owner", "[3]", vec![link("test", "", "k")], false, group),
        ("empty key", "[3]", vec![link("test", "t", "")], false, group),
    ] {
        let mut rows = vec![("input_sets", values(&[("digest", &digest), ("members", members)], &[]))];
        rows.extend(links);
        let mut expected = rows.clone();
        rows.extend(Inputs::damaged_member("build:cargo:a", 3));
        if held { expected = rows.clone(); }
        let store = Inputs(Mutex::new(rows));
        let mut unread = Vec::new();
        sweep_rows(&store, &[], &mut unread).unwrap();
        assert_eq!(store.0.into_inner().unwrap(), expected, "{case}");
        assert_eq!(unread.len(), 1, "{case}");
        assert_eq!(unread[0].unread.name, owner, "{case}");
    }
}
