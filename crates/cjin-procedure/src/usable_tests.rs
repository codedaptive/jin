// codechi:test zut
use crate::usable::usable;
use cjin_ting::{Note, Reach};
use std::collections::BTreeSet;

#[test]
fn stale_files_and_stopping_notes() {
    let left = BTreeSet::from(["away".to_string()]);
    for (stale, kind, stop) in [
        (vec!["away"], Some("stale"), None),
        (vec!["away", "here"], None, Some("stale: here")),
        (vec![], Some("stale"), Some("stale: count")),
        (vec![], None, None),
        (vec!["away"], Some("cut-short"), Some("cut-short: count")),
        (vec!["away", "here"], Some("stale"), Some("stale: count")),
    ] {
        let reach = Reach {
            stale: stale.into_iter().map(String::from).collect(),
            notes: kind.into_iter().map(|k| Note { kind: k.into(), detail: "count".into() }).collect(),
            ..Reach::default()
        };
        assert_eq!(usable(&reach, &left).err().as_deref(), stop, "{reach:?}");
    }
}
