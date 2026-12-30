// codechi:test zut
use crate::listing::remember_listing;
use crate::unkept_roots::unkept_roots;
use crate::unlistable_nodes_tests::{overlaps, parts};
use cjin_cases::RunnerConfig;
use cjin_nodes::ROOT;
use cjin_repo::FileStates;
use cjin_store::{History, Inventories};
use std::collections::BTreeMap;
use store_memory::Memory;

#[test]
fn only_a_listing_of_the_root_itself_at_its_code_answers() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["d".into(), "a".into()], program: None,
    }];
    let states = |code: &str| FileStates(BTreeMap::from([
        ("a/b/test.py".into(), code.into()), ("d/test.py".into(), "1".into()),
    ]));
    for (label, id, note, expected) in [
        ("current code", "zone:a", Some(("py:a", "2")), vec![]),
        ("newer unreadable note blocks a clean answer", "zone:a", Some(("py:a", "2")), vec!["py:a"]),
        ("newer failed note blocks a clean answer", "zone:a", Some(("py:a", "2")), vec!["py:a"]),
        ("newer never-equal note blocks a clean answer", "zone:a", Some(("py:a", "2")), vec!["py:a"]),
        ("keyed note without its inventory", "zone:a", None, vec!["py:a"]),
        ("keyed note with its inventory", "zone:a", None, vec![]),
        ("key belongs to another source", "zone:a", None, vec!["py:a"]),
        ("different code", "zone:a", Some(("py:a", "1")), vec!["py:a"]),
        ("current root covers a child", "zone:a/b", Some(("py:a", "2")), vec![]),
        ("stale root does not cover a child", "zone:a/b", Some(("py:a", "1")), vec!["py:a"]),
        ("a clean listing of a folder inside root a does not answer the whole root", "zone:a", Some(("py:a/b", "2")), vec!["py:a"]),
        ("folder inside root a, different code", "zone:a", Some(("py:a/b", "1")), vec!["py:a"]),
        ("no notes", "zone:a", None, vec!["py:a"]),
        ("no notes, every root", ROOT, None, vec!["py:d", "py:a"]),
        ("one of two roots", ROOT, Some(("py:d", "2")), vec!["py:a"]),
        ("no root overlaps", "zone:c", None, vec![]),
    ] {
        let store = Memory::default();
        if let Some((source, code)) = note {
            remember_listing(&store, &states(code), source, None).unwrap();
        }
        if label == "keyed note with its inventory" || label == "key belongs to another source" {
            let source = if label == "key belongs to another source" { "py:d" } else { "py:a" };
            store.save_inventory_needing(source, "key", &[], &[], &[], None, &[]).unwrap();
        }
        if label == "keyed note without its inventory" || label == "keyed note with its inventory" || label == "key belongs to another source" {
            let code = states("2").code_hash(&["a".into()]);
            store.save_feedback("listing", &["py:a".into()], &format!("py:a\t{code}\t\t{{}}\t{code}\tkey")).unwrap();
        }
        if label == "newer unreadable note blocks a clean answer" {
            remember_listing(&store, &states(cjin_rows::UNREADABLE), "py:a", None).unwrap();
        }
        if label == "newer failed note blocks a clean answer" {
            remember_listing(&store, &states("2"), "py:a", Some("failed")).unwrap();
        }
        if label == "newer never-equal note blocks a clean answer" {
            store.save_feedback("listing", &["py:a".into(), "never-equal".into()], "py:a\tunchecked\t").unwrap();
        }
        let actual = unkept_roots(&store, &states("2"), &runners, &runners, [id], &overlaps, &parts).unwrap();
        assert_eq!(actual.get(id).cloned().unwrap_or_default(), expected, "{label}");
        assert_eq!(actual.contains_key(id), !expected.is_empty(), "{label}");
    }
}
