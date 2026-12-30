// codechi:test zut
use crate::kept_failure::kept_failure;
use cjin_cases::RunnerConfig;
use cjin_discovery::kept_listings;
use cjin_rows::{Row, WT};
use cjin_store::{History, Inventories, LISTING_NOTE_KIND};
use store_memory::Memory;

#[test]
fn show_answers_from_a_failed_root_inventory_with_no_note() {
    let runners = [RunnerConfig { name: "py".into(), kind: "pytest".into(), roots: vec!["a".into()], program: None }];
    let store = Memory::default();
    store.save_failed_inventory("py:a", "key", &[Row::new(WT, "common.py", "1")], "1:broken").unwrap();
    let actual = kept_failure(&store, &[], &|_| "1".into(), &runners, "py:a", None, &Default::default()).unwrap();
    assert_eq!(actual.as_deref(), Some("broken"));
}

#[test]
fn any_matching_failure_of_the_runner_answers() {
    let outer = ("py:a", "outer", "1");
    let inner = ("py:a/sub", "inner", "1");
    let own = Some("py:a/sub");
    let matching = ("py:a/sub/t", "z", "1");
    let newer = ("py:a/sub/t", "b", "1");
    let stale = ("py:a/sub/t", "a", "2");
    for (label, roots, root, failures, expected) in [
        ("outer first", ["a", "a/sub"], None, vec![outer, inner], Some("outer")),
        ("inner first", ["a/sub", "a"], None, vec![outer, inner], Some("inner")),
        ("proven excludes enclosing listings", ["a", "a/sub"], own, vec![outer, inner], None),
        ("one matching failure", ["a", "a/sub"], own, vec![matching], Some("z")),
        ("newer stale", ["a", "a/sub"], own, vec![matching, stale], Some("z")),
        ("newest matching not lexical", ["a", "a/sub"], own, vec![stale, newer, matching], Some("z")),
        ("other runner", ["a", "a/sub"], None, vec![("js:a/sub/t", "bad", "1")], None),
    ] {
        let runners = [RunnerConfig {
            name: "py".into(), kind: "pytest".into(), roots: roots.map(Into::into).into(), program: None,
        }];
        let store = Memory::default();
        for (source, key, hash) in failures {
            store.save_failed_inventory(source, key, &[Row::new(WT, "common.py", hash)], &format!("1:{key}")).unwrap();
            store.save_feedback(LISTING_NOTE_KIND, &[key.into()], &format!("{source}\tprior\tnote\t\t\t{key}")).unwrap();
        }
        let actual = kept_failure(&store, &kept_listings(&store).unwrap(), &|_| "1".into(),
            &runners, "py:a/sub/t", root, &Default::default()).unwrap();
        assert_eq!(actual.as_deref(), expected, "{label}");
    }
}
